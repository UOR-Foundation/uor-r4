#!/usr/bin/env python3
"""Matched transformer comparator for the geometric stack.

Same corpus, same tokenizer, same 512-token windows, same 8,192 vocabulary, same panel, same
rank-code metric. Different: attention instead of the geometric core.

The embedding is 8192 x 384 like ours (3.15 M parameters, 97 % of both models), the head is tied to
it, and positions use RoPE so they cost no parameters. The core is sized to match ours (~86 k): with
width w and L blocks the core is 2*384*w + L*12*w^2, so w=64, L=1 gives 98 k against our 86 k.

Usage:
  tf_baseline.py build            # write the window tables once
  tf_baseline.py train --width 64 --layers 1 --steps 12288 --lr 1e-3
  tf_baseline.py eval --model runs/w64.pt
"""
import argparse, json, math, os, sys, time
import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

CORPUS = "/mnt/plexpool/uor-r4-corpus/tokens-8k-clean-2026-11-17"
DEV = "/tmp/opencode/dev"
OUT = "/tmp/opencode/tf"
CTX, VOCAB, BOS = 512, 8192, 0
D_MODEL = 384


def build_windows(tokens, mask, context=CTX):
    n = min(len(tokens), len(mask))
    tokens, mask = tokens[:n], mask[:n]
    starts = np.flatnonzero(tokens == BOS)
    ends = np.append(starts[1:], n)
    xs, ys, ms = [], [], []
    for ds, de in zip(starts, ends):
        if de - ds <= 1:
            continue
        cur = ds + 1
        while cur < de:
            te = min(cur + context, de)
            ws = max(te - 1 - context, ds)
            active = te - 1 - ws
            x = np.full(context, BOS, dtype=np.uint16)
            x[:active] = tokens[ws:ws + active]
            y = np.zeros(context, dtype=np.uint16)
            m = np.zeros(context, dtype=np.uint8)
            p = np.arange(cur, te)
            off = p - 1 - ws
            keep = (tokens[p] != BOS) & (mask[p] == 1)
            if keep.any():
                got = off[keep]
                y[got] = tokens[p][keep]
                m[got] = 1
                xs.append(x); ys.append(y); ms.append(m)
            cur = te
    if not xs:
        return (np.zeros((0, context), np.uint16),) * 3
    return np.stack(xs), np.stack(ys), np.stack(ms)


def cmd_build(_):
    os.makedirs(OUT, exist_ok=True)
    tok = np.fromfile(f"{CORPUS}/tokens.u16", dtype="<u2")
    msk = np.fromfile(f"{CORPUS}/response_mask.u8", dtype=np.uint8)
    print(f"corpus tokens {len(tok)} mask {len(msk)}", flush=True)
    x, y, m = build_windows(tok, msk)
    print(f"train windows {len(x)} scored {int(m.sum())}", flush=True)
    np.save(f"{OUT}/train_x.npy", x); np.save(f"{OUT}/train_y.npy", y); np.save(f"{OUT}/train_m.npy", m)
    del tok, msk, x, y, m
    dtok = np.fromfile(f"{DEV}/tokens.u16", dtype="<u2", offset=64)
    dmsk = np.fromfile(f"{DEV}/response_mask.u8", dtype=np.uint8)
    dx, dy, dm = build_windows(dtok[:65536], dmsk[:65536])
    print(f"dev windows {len(dx)} scored {int(dm.sum())}", flush=True)
    np.save(f"{OUT}/dev_x.npy", dx); np.save(f"{OUT}/dev_y.npy", dy); np.save(f"{OUT}/dev_m.npy", dm)
    json.dump({"train_windows": int(len(dx)) if False else None}, open(f"{OUT}/built.json", "w"))


class Block(nn.Module):
    def __init__(self, w, heads, mlp):
        super().__init__()
        self.h = heads
        self.ln1 = nn.LayerNorm(w)
        self.qkv = nn.Linear(w, 3 * w, bias=False)
        self.out = nn.Linear(w, w, bias=False)
        self.ln2 = nn.LayerNorm(w)
        self.up = nn.Linear(w, mlp, bias=False)
        self.down = nn.Linear(mlp, w, bias=False)

    def forward(self, x, cos, sin):
        b, t, w = x.shape
        h = self.ln1(x)
        q, k, v = self.qkv(h).split(w, dim=2)
        q = q.view(b, t, self.h, w // self.h).transpose(1, 2)
        k = k.view(b, t, self.h, w // self.h).transpose(1, 2)
        v = v.view(b, t, self.h, w // self.h).transpose(1, 2)
        q = apply_rope(q, cos, sin)
        k = apply_rope(k, cos, sin)
        a = F.scaled_dot_product_attention(q, k, v, is_causal=True)
        a = a.transpose(1, 2).contiguous().view(b, t, w)
        x = x + self.out(a)
        x = x + self.down(F.gelu(self.up(self.ln2(x))))
        return x


def apply_rope(x, cos, sin):
    # interleaved pairs (2i, 2i+1)
    x1, x2 = x[..., 0::2], x[..., 1::2]
    t = cos.shape[0]
    c, s = cos[:t], sin[:t]
    o1 = x1 * c - x2 * s
    o2 = x1 * s + x2 * c
    return torch.stack((o1, o2), dim=-1).flatten(-2)


class GPT(nn.Module):
    def __init__(self, width, layers, heads, mlp):
        super().__init__()
        self.emb = nn.Embedding(VOCAB, D_MODEL)
        self.inp = nn.Linear(D_MODEL, width, bias=False)
        self.blocks = nn.ModuleList([Block(width, heads, mlp) for _ in range(layers)])
        self.out = nn.Linear(width, D_MODEL, bias=False)
        self.ln_f = nn.LayerNorm(width)
        # RoPE angles live on the head, not on the model width: head_dim/2 pairs.
        hd = width // heads
        inv = torch.exp(-math.log(10000.0) * torch.arange(0, hd, 2).float() / hd)
        pos = torch.arange(CTX).float()
        ang = torch.outer(pos, inv)
        self.register_buffer("cos", ang.cos(), persistent=False)
        self.register_buffer("sin", ang.sin(), persistent=False)

    def forward(self, x):
        h = self.inp(self.emb(x))
        for blk in self.blocks:
            h = blk(h, self.cos, self.sin)
        h = self.out(self.ln_f(h))
        return h @ self.emb.weight.T  # tied head


def param_count(m):
    seen, total = set(), 0
    for p in m.parameters():
        if id(p) in seen:
            continue
        seen.add(id(p)); total += p.numel()
    return total


def cmd_train(a):
    torch.manual_seed(a.seed); np.random.seed(a.seed)
    x = np.load(f"{OUT}/train_x.npy", mmap_mode="r")
    y = np.load(f"{OUT}/train_y.npy", mmap_mode="r")
    m = np.load(f"{OUT}/train_m.npy", mmap_mode="r")
    n = len(x)
    model = GPT(a.width, a.layers, a.heads, a.mlp).cuda()
    core = param_count(model) - VOCAB * D_MODEL
    print(f"params {param_count(model):,} core {core:,} (ours 86,400)", flush=True)
    opt = torch.optim.AdamW(model.parameters(), lr=a.lr, weight_decay=0.01, betas=(0.9, 0.95))
    warm = min(200, a.steps // 20)
    sched = torch.optim.lr_scheduler.LambdaLR(
        opt, lambda s: min(1.0, (s + 1) / max(1, warm)) if s < a.steps else 0.1)
    t0 = time.time(); tokens = 0
    for step in range(a.steps):
        idx = np.random.randint(0, n, a.batch)
        xb = torch.from_numpy(np.asarray(x[idx], dtype=np.int64)).cuda()
        yb = torch.from_numpy(np.asarray(y[idx], dtype=np.int64)).cuda()
        mb = torch.from_numpy(np.asarray(m[idx]).astype(bool)).cuda()
        logits = model(xb)
        loss = F.cross_entropy(logits[mb], yb[mb])
        opt.zero_grad(set_to_none=True); loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
        opt.step(); sched.step(); tokens += xb.numel()
        if step % 512 == 0 or step == a.steps - 1:
            print(f"step {step} loss {loss.item():.4f} {tokens/(time.time()-t0):.0f} tok/s", flush=True)
    os.makedirs(f"{OUT}/runs", exist_ok=True)
    path = f"{OUT}/runs/w{a.width}l{a.layers}_lr{a.lr}_s{a.seed}.pt"
    torch.save({"model": model.state_dict(), "cfg": vars(a)}, path)
    print("saved", path, flush=True)


@torch.no_grad()
def cmd_eval(a):
    dev_x = np.load(f"{OUT}/dev_x.npy"); dev_y = np.load(f"{OUT}/dev_y.npy"); dev_m = np.load(f"{OUT}/dev_m.npy")
    ck = torch.load(a.model, weights_only=False)
    c = ck["cfg"]
    model = GPT(c["width"], c["layers"], c["heads"], c["mlp"]).cuda().eval()
    model.load_state_dict(ck["model"])
    bits, rows, top1, top8 = 0.0, 0, 0, 0
    for i in range(len(dev_x)):
        xb = torch.from_numpy(dev_x[i][None].astype(np.int64)).cuda()
        yb = torch.from_numpy(dev_y[i].astype(np.int64)).cuda()
        mb = torch.from_numpy(dev_m[i].astype(bool)).cuda()
        if not mb.any():
            continue
        logits = model(xb)[0][mb]
        tgt = yb[mb]
        t = logits.gather(1, tgt[:, None]).squeeze(1)
        above = (logits > t[:, None]).sum(1)
        bits += float(torch.log2(above.float() + 2).sum())
        rows += tgt.numel()
        top1 += int((logits.argmax(1) == tgt).sum())
        kth = logits.topk(8, dim=1).indices
        top8 += int((kth == tgt[:, None]).any(1).sum())
    print(f"rows {rows} bits {bits/rows:.4f} top1 {top1}/{rows} top8 {top8}/{rows}", flush=True)


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("build")
    t = sub.add_parser("train")
    t.add_argument("--width", type=int, default=64); t.add_argument("--layers", type=int, default=1)
    t.add_argument("--heads", type=int, default=4); t.add_argument("--mlp", type=int, default=256)
    t.add_argument("--steps", type=int, default=12288); t.add_argument("--batch", type=int, default=6)
    t.add_argument("--lr", type=float, default=1e-3); t.add_argument("--seed", type=int, default=1)
    e = sub.add_parser("eval"); e.add_argument("--model", required=True)
    a = ap.parse_args()
    {"build": cmd_build, "train": cmd_train, "eval": cmd_eval}[a.cmd](a)
