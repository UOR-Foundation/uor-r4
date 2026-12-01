#!/usr/bin/env python3
"""A matched transformer control for the 6.3M geometric-stack probe.

Trains a 6-layer, width-256, 8k-vocabulary causal transformer on the same token stream, the same
100.7M-token budget, and the same response mask as `train-in-space`, and reports the same ranking
metric (mean log2(rank+1) over response targets) on the same held-out split. No matmul restriction:
this is the control, not the product.

Usage:
  probe_transformer.py --train-tokens TOKENS.u16 --train-mask MASK.u8 \
    --dev-tokens TOKENS.u16 --dev-mask MASK.u8 --out REPORT.json [--steps 8192] [--batch 24]
"""
import argparse
import json
import math
import os
import time

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F


class Block(nn.Module):
    def __init__(self, width, heads, mlp):
        super().__init__()
        self.ln1 = nn.LayerNorm(width)
        self.qkv = nn.Linear(width, 3 * width, bias=False)
        self.proj = nn.Linear(width, width, bias=False)
        self.ln2 = nn.LayerNorm(width)
        self.up = nn.Linear(width, mlp, bias=False)
        self.down = nn.Linear(mlp, width, bias=False)
        self.heads = heads

    def forward(self, x):
        b, t, d = x.shape
        q, k, v = self.qkv(self.ln1(x)).chunk(3, dim=-1)
        q = q.view(b, t, self.heads, d // self.heads).transpose(1, 2)
        k = k.view(b, t, self.heads, d // self.heads).transpose(1, 2)
        v = v.view(b, t, self.heads, d // self.heads).transpose(1, 2)
        a = F.scaled_dot_product_attention(q, k, v, is_causal=True)
        a = a.transpose(1, 2).contiguous().view(b, t, d)
        x = x + self.proj(a)
        x = x + self.down(F.gelu(self.up(self.ln2(x))))
        return x


class GPT(nn.Module):
    def __init__(self, vocab, width, heads, layers, mlp, context):
        super().__init__()
        self.tok = nn.Embedding(vocab, width)
        self.pos = nn.Embedding(context, width)
        self.blocks = nn.ModuleList([Block(width, heads, mlp) for _ in range(layers)])
        self.ln = nn.LayerNorm(width)
        self.head = nn.Linear(width, vocab, bias=False)
        self.context = context
        self.apply(self._init)
        for block in self.blocks:
            nn.init.normal_(block.proj.weight, std=0.02 / math.sqrt(2 * layers))
            nn.init.normal_(block.down.weight, std=0.02 / math.sqrt(2 * layers))

    @staticmethod
    def _init(module):
        if isinstance(module, nn.Linear):
            nn.init.normal_(module.weight, std=0.02)
        elif isinstance(module, nn.Embedding):
            nn.init.normal_(module.weight, std=0.02)

    def forward(self, idx):
        b, t = idx.shape
        pos = torch.arange(t, device=idx.device)
        x = self.tok(idx) + self.pos(pos)
        for block in self.blocks:
            x = block(x)
        return self.head(self.ln(x))


def load_uort(path):
    raw = open(path, "rb").read()
    if raw[:4] != b"UORT":
        raise SystemExit(f"{path}: not a UORT file")
    count = int.from_bytes(raw[8:16], "little")
    payload = np.frombuffer(raw, dtype="<u2", count=count, offset=64)
    return payload


def bos_starts(tokens):
    return np.flatnonzero(tokens == 0)


def batch(starts, tokens, mask, context, batch_size, rng):
    idx = rng.integers(0, len(starts), size=batch_size)
    x = np.empty((batch_size, context), dtype=np.int64)
    y = np.empty((batch_size, context), dtype=np.int64)
    m = np.empty((batch_size, context), dtype=np.float32)
    for row, i in enumerate(idx):
        s = int(starts[i])
        s = min(s, len(tokens) - context - 1)
        x[row] = tokens[s : s + context]
        y[row] = tokens[s + 1 : s + context + 1]
        m[row] = mask[s + 1 : s + context + 1]
    return torch.from_numpy(x), torch.from_numpy(y), torch.from_numpy(m)


def document_windows(tokens, mask, context):
    """The trainer's `build_document_windows`: per document, chunks of at most `context` targets,
    each scored from the `context` tokens before the chunk's last target, padded with BOS."""
    docs = np.flatnonzero(tokens == 0)
    windows = []
    for di, ds in enumerate(docs):
        de = int(docs[di + 1]) if di + 1 < len(docs) else len(tokens)
        if de - ds <= 1:
            continue
        p = int(ds) + 1
        while p < de:
            pe = min(p + context, de)
            ws = max(pe - 1 - context, int(ds))
            active = (pe - 1) - ws
            inp = np.zeros(context, dtype=np.int64)
            inp[:active] = tokens[ws : ws + active]
            offs = []
            tgts = []
            for q in range(p, pe):
                if tokens[q] != 0 and mask[q] == 1:
                    offs.append(q - 1 - ws)
                    tgts.append(int(tokens[q]))
            if offs:
                windows.append((inp, np.array(offs, dtype=np.int64), np.array(tgts, dtype=np.int64)))
            p = pe
    return windows


def score_windows(model, windows, device, batch_size=32):
    model.eval()
    total_bits = 0.0
    total_ce = 0.0
    total = 0
    with torch.no_grad(), torch.autocast("cuda", dtype=torch.bfloat16):
        for i in range(0, len(windows), batch_size):
            chunk = windows[i : i + batch_size]
            x = torch.from_numpy(np.stack([w[0] for w in chunk])).to(device)
            logits = model(x).float()
            for row, (_, offs, tgts) in enumerate(chunk):
                sel = logits[row].index_select(0, torch.from_numpy(offs).to(device))
                tgt = torch.from_numpy(tgts).to(device)
                target = sel.gather(1, tgt.unsqueeze(1)).squeeze(1)
                rank = (sel > target.unsqueeze(1)).sum(1) + 1
                total_bits += float(torch.log2(rank.float()).sum())
                total_ce += float(F.cross_entropy(sel, tgt, reduction="sum"))
                total += len(tgts)
    return total_bits / total, total_ce / total, total


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--train-tokens", required=True)
    parser.add_argument("--train-mask", required=True)
    parser.add_argument("--dev-tokens", required=True)
    parser.add_argument("--dev-mask", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--steps", type=int, default=8192)
    parser.add_argument("--batch", type=int, default=24)
    parser.add_argument("--context", type=int, default=512)
    parser.add_argument("--width", type=int, default=256)
    parser.add_argument("--heads", type=int, default=8)
    parser.add_argument("--layers", type=int, default=6)
    parser.add_argument("--mlp", type=int, default=384)
    parser.add_argument("--vocab", type=int, default=8192)
    parser.add_argument("--dev-token-limit", type=int, default=524288)
    parser.add_argument("--lr", type=float, default=1e-3)
    parser.add_argument("--warmup", type=int, default=200)
    parser.add_argument("--seed", type=int, default=1)
    args = parser.parse_args()

    torch.manual_seed(args.seed)
    np.random.seed(args.seed)
    device = "cuda" if torch.cuda.is_available() else "cpu"
    if device != "cuda":
        raise SystemExit("CUDA is required for the probe")
    tokens = load_uort(args.train_tokens)
    mask = np.memmap(args.train_mask, dtype=np.uint8, mode="r")
    dev_tokens = load_uort(args.dev_tokens)
    dev_mask = np.memmap(args.dev_mask, dtype=np.uint8, mode="r")
    train_starts = bos_starts(tokens)
    dev_starts = bos_starts(dev_tokens)
    dev_starts = dev_starts[dev_starts < min(args.dev_token_limit, len(dev_tokens))]
    print(
        f"train tokens {len(tokens):,} bos {len(train_starts):,}; "
        f"dev tokens {len(dev_tokens):,} bos {len(dev_starts):,}"
    )

    model = GPT(args.vocab, args.width, args.heads, args.layers, args.mlp, args.context).to(device)
    params = sum(p.numel() for p in model.parameters())
    opt = torch.optim.AdamW(model.parameters(), lr=args.lr, betas=(0.9, 0.95), weight_decay=0.1)
    rng = np.random.default_rng(args.seed)
    started = time.time()
    for step in range(args.steps):
        lr = args.lr * min(1.0, (step + 1) / args.warmup) * 0.5 * (
            1.0 + math.cos(math.pi * step / args.steps)
        )
        for group in opt.param_groups:
            group["lr"] = lr
        x, y, m = batch(train_starts, tokens, mask, args.context, args.batch, rng)
        x, y, m = x.to(device), y.to(device), m.to(device)
        with torch.autocast("cuda", dtype=torch.bfloat16):
            logits = model(x)
            loss = F.cross_entropy(
                logits.reshape(-1, args.vocab), y.reshape(-1), reduction="none"
            ).reshape_as(y)
            loss = (loss * m).sum() / m.sum().clamp_min(1)
        opt.zero_grad(set_to_none=True)
        loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
        opt.step()
        if step % 512 == 0 or step + 1 == args.steps:
            print(
                f"step {step} loss {float(loss.detach()):.5f} lr {lr:.2e} "
                f"{time.time() - started:.0f}s",
                flush=True,
            )

    cap = min(args.dev_token_limit, len(dev_tokens))
    windows = document_windows(dev_tokens[:cap], dev_mask[:cap], 192)
    bits, ce, targets = score_windows(model, windows, device)
    report = {
        "schema": "uor-r4.probe-transformer/1",
        "params": params,
        "steps": args.steps,
        "batch": args.batch,
        "context": args.context,
        "tokens_seen": args.steps * args.batch * args.context,
        "width": args.width,
        "layers": args.layers,
        "mlp": args.mlp,
        "vocab": args.vocab,
        "dev_windows": int(len(windows)),
        "dev_window_context": 192,
        "dev_targets": int(targets),
        "dev_bits": bits,
        "dev_ce": ce,
        "seconds": time.time() - started,
        "device": torch.cuda.get_device_name(0),
    }
    json.dump(report, open(args.out, "w"), indent=1)
    print(json.dumps(report, indent=1))


if __name__ == "__main__":
    main()
