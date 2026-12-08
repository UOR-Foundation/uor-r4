"""Parity reference for the Rust Hopf-MoE trainer (PARITY-SPEC.md, gates G1-G3).

Imports the owner's train_uor_r4_gpu.py unchanged and patches in the fixes the Rust trainer makes:
  B2  the embedding lookup reads the ternary table (as the Studio does), tied with the LM head;
  B4  one quantizer for training and export: scale = max(mean|w|, 1e-6) summed in numpy's pairwise
      order, q = clamp(rint(w / scale), -1, 1);
  B3  (with --b3) a 6-bit straight-through quantizer on every ternary product's input, as the
      Studio's WebGPU path (scale = maxAbs/63 per 32-block).
Runs in fp32 with TF32 off and writes, for the Rust side to reproduce:
  init.npz     initial state_dict          tokens.npy  the token stream
  g1.npz       logits, per-layer hidden states, ce, aux, loss and every gradient (first micro-batch)
  g2.json      50 AdamW steps: ce, aux, lr and pre-clip grad norm per step;   g2_final.npz weights
  g3.uor-r4.bin  the patched exporter's file for init.npz
Usage (wick, ~/uor-r4-train):
  .venv/bin/python parity_ref.py --script train_uor_r4_gpu.py --out DIR [--b3] [--full]
--full builds the exp-hopf-moe-380m shape instead of the tiny one and writes only init.npz and the
G3 file (the exporter's numpy sums over 37.7M-element tensors are the case worth checking).
"""

import argparse
import importlib.util
import json
import math
import os

import numpy as np
import torch
import torch.nn.functional as F

TINY = dict(layers=2, hidden=64, inter=32, heads=4, kv_heads=2, max_seq=32, num_experts=4, top_k=2, expert_inter=32)
TINY_VOCAB = 96
B, T = 2, 16
ACCUM = 2
STEPS = 50
LR = 3e-3
AUX = 0.01


def load_script(path):
    spec = importlib.util.spec_from_file_location("uor_ref", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def numpy_order_block_mean_abs(blocks):
    """mean |x| over the last axis (32), in numpy's float32 pairwise order (8 accumulators)."""
    a = blocks.abs()
    r = a[..., 0:8] + a[..., 8:16]
    r = r + a[..., 16:24]
    r = r + a[..., 24:32]
    s = ((r[..., 0] + r[..., 1]) + (r[..., 2] + r[..., 3])) + ((r[..., 4] + r[..., 5]) + (r[..., 6] + r[..., 7]))
    return s / 32.0


def ste_fixed(w, num_planes=1):
    assert num_planes == 1, "the Rust trainer implements 1-plane ternary"
    rows, cols = w.shape
    pad = (32 - cols % 32) % 32
    wp = F.pad(w, (0, pad)) if pad else w
    blocks = wp.view(rows, -1, 32)
    scale = numpy_order_block_mean_abs(blocks).unsqueeze(-1).clamp(min=1e-6)
    q = torch.clamp(torch.round(blocks / scale), -1.0, 1.0)
    deq = (q * scale).view(rows, -1)[:, :cols]
    return w + (deq - w).detach()


def x6_ste(x):
    shape = x.shape
    cols = shape[-1]
    pad = (32 - cols % 32) % 32
    xf = x.reshape(-1, cols)
    xp = F.pad(xf, (0, pad)) if pad else xf
    b = xp.view(xp.shape[0], -1, 32)
    scale = b.abs().amax(dim=-1, keepdim=True) / 63.0
    safe = torch.where(scale > 0, scale, torch.ones_like(scale))
    q = torch.where(scale > 0, torch.clamp(torch.round(b.abs() / safe), max=63.0), torch.zeros_like(b))
    deq = torch.where(b < 0, -(q * scale), q * scale).view(xp.shape)[:, :cols].reshape(shape)
    return x + (deq - x).detach()


def pack_fixed(weight_f32, num_planes=1):
    """The script's pack_ternary_z256_numpy with B4: stored scale clamped at 1e-6, q = rint(w / scale)."""
    assert num_planes == 1
    rows, cols = weight_f32.shape
    bpr = (cols + 31) // 32
    pad = bpr * 32 - cols
    w = np.pad(weight_f32, ((0, 0), (0, pad))) if pad > 0 else weight_f32
    w_blocks = w.reshape(rows * bpr, 32)
    scales = np.maximum(np.mean(np.abs(w_blocks), axis=1).astype(np.float32), np.float32(1e-6))
    q = np.clip(np.round(w_blocks / scales[:, None]), -1, 1).astype(np.int32)
    mag = np.abs(q)
    shifts = (np.uint32(1) << np.arange(32, dtype=np.uint32))[None, :]
    sign_bits = np.sum(((q < 0).astype(np.uint32) * shifts), axis=1, dtype=np.uint32)
    m0 = np.sum((((mag & 1) != 0).astype(np.uint32) * shifts), axis=1, dtype=np.uint32)
    packed = np.stack([sign_bits, m0], axis=1).reshape(-1).astype(np.uint32)
    recon = (q * scales[:, None])[:, :32]
    sig = float(np.sum(w_blocks * w_blocks))
    err = float(np.sum((w_blocks - recon) ** 2))
    snr_db = 10.0 * math.log10(sig / max(err, 1e-12)) if sig > 0 else 40.0
    zero_frac = float(np.mean(q == 0))
    return packed, scales, snr_db, zero_frac


def install_fixes(M, b3):
    M.ste_quantize_z256 = ste_fixed
    M.pack_ternary_z256_numpy = pack_fixed

    def linear_forward(self, x):
        return F.linear(x6_ste(x) if b3 else x, ste_fixed(self.weight, self.num_planes))

    M.TernaryLinear.forward = linear_forward

    def model_forward(self, idx, hidden_out=None):
        Bn, Tn = idx.shape
        w_tab = ste_fixed(self.embed.weight, self.num_planes)
        x = F.embedding(idx, w_tab)  # B2
        cos = self.rope_cos[:, :, :Tn, :].to(x.dtype)
        sin = self.rope_sin[:, :, :Tn, :].to(x.dtype)
        hopf_q = M.compute_token_hopf_s3(idx)
        total_aux = x.new_zeros((), dtype=torch.float32)
        for layer in self.layers:
            x, aux = layer(x, cos, sin, self.causal_mask, hopf_q)
            total_aux = total_aux + aux.float()
            if hidden_out is not None:
                hidden_out.append(x.detach().clone())
        x = self.final_norm(x)
        logits = F.linear(x6_ste(x) if b3 else x, w_tab)
        return logits, total_aux / max(1, len(self.layers))

    M.UorR4Model.forward = model_forward


def state_npz(model, path):
    np.savez(path, **{k: v.detach().float().cpu().numpy() for k, v in model.state_dict().items()})


def micro_batch(tokens, k, device):
    need = B * (T + 1)
    chunk = torch.tensor(tokens[k * need:(k + 1) * need], dtype=torch.long, device=device).view(B, T + 1)
    return chunk[:, :-1], chunk[:, 1:]


def lr_at(step):
    warmup = min(400, max(10, STEPS // 20))
    if step < warmup:
        return LR * step / float(warmup)
    progress = (step - warmup) / max(1, STEPS - warmup)
    return LR * (0.1 + 0.9 * 0.5 * (1.0 + math.cos(math.pi * progress)))


# Edge cases for the data gate: blank lines, CRLF and bare CR, invalid JSON, invalid UTF-8, a BOM,
# Python-only whitespace (\x1c, \xa0) around a record, non-string fields, reasoning, every schema branch.
EDGE_FILES = {
    "a.jsonl": [
        b'{"messages":[{"role":"user","content":"hi"}],"turns":[{"answer":"hello","reasoning":"think"}]}\n',
        b"\n",
        b'   {"text":"plain text record"}  \r\n',
        b'{"broken": \n',
        b'\x1c\xc2\xa0{"question":"q?","answer":"a!"}\xc2\xa0\n',
        b'{"messages":[{"role":"user","content":"x\\u00e9\xff\xfey"},7],"turns":[{"answer":3},{"answer":null}]}\n',
        b'{"prompt":"p","completion":"c","reasoning":""}\r{"instruction":"do","input":" in ","output":"done"}\n',
    ],
    "b.jsonl": [
        b'\xef\xbb\xbf{"text":"bom line"}\n',
        b'{"messages":[{"role":"assistant","content":"x","reasoning_content":"r"},{"role":true,"content":1.5}]}\n',
        b'{"conversations":[{"from":"human","value":"v1"},{"from":"GPT","value":"v2"},{"role":"system","content":"s"}]}\n',
        b'{"content":"","body":"body wins"}\n',
        b'{"messages":[],"turns":[]}\n',
        b'{"answer":"no question"}\n',
        b'not json at all\n',
        b'{"text":"last line without newline"}',
    ],
    "sub/c.jsonl": [
        b'{"text":"nested file"}\n',
        b'{"messages":[{"role":"user","content":"u"}],"turns":[{"answer":"a","reasoning":null}]}\n',
    ],
}


def data_dump(M, args):
    """D1/D2 reference: RNG ops, tool texts, an edge-case corpus and the real corpus head."""
    import random

    from tokenizers import Tokenizer

    out = args.out
    os.makedirs(out, exist_ok=True)
    r = random.Random(42)
    order = list(range(225))
    r.shuffle(order)
    rand = [r.random() for _ in range(1000)]
    choices = [r.choice(list(range(9))) for _ in range(200)]
    order2 = list(range(7))
    r.shuffle(order2)
    with open(os.path.join(out, "rng.json"), "w") as f:
        json.dump({"shuffle225": order, "random": [repr(x) for x in rand], "choice9": choices,
                   "shuffle7": order2}, f)
    with open(os.path.join(out, "tool_texts.json"), "w", encoding="utf-8") as f:
        json.dump([M.format_chatml(ex) for ex in M.STUDIO_TOOL_EXAMPLES], f, ensure_ascii=True)

    edge = os.path.join(out, "edge")
    for name, lines in EDGE_FILES.items():
        p = os.path.join(edge, name)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "wb") as f:
            f.write(b"".join(lines))
    st = M.stream_text_records(edge, mix_studio_tools=0.3)
    with open(os.path.join(out, "edge_texts.json"), "w", encoding="utf-8") as f:
        json.dump([next(st) for _ in range(400)], f, ensure_ascii=True)

    from huggingface_hub import hf_hub_download

    tok = Tokenizer.from_file(hf_hub_download(args.tokenizer, "tokenizer.json"))
    if args.data:
        st = M.stream_text_records(args.data, mix_studio_tools=0.05)
        ids, texts = [], 0
        while len(ids) < args.data_tokens:
            ids.extend(tok.encode(next(st)).ids)
            texts += 1
        np.save(os.path.join(out, "corpus_tokens.npy"), np.array(ids[: args.data_tokens], dtype=np.uint32))
        with open(os.path.join(out, "corpus_meta.json"), "w") as f:
            json.dump({"data": args.data, "tokens": args.data_tokens, "texts": texts}, f)
    print(f"[parity_ref] data dump written to {out}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--script", default="train_uor_r4_gpu.py")
    ap.add_argument("--out", required=True)
    ap.add_argument("--b3", action="store_true")
    ap.add_argument("--full", action="store_true")
    ap.add_argument("--tokenizer", default="HuggingFaceTB/SmolLM2-135M-Instruct")
    ap.add_argument("--data-dump", action="store_true", help="write the D1/D2 data-gate reference instead")
    ap.add_argument("--data", default="", help="real corpus for D1 (with --data-dump)")
    ap.add_argument("--data-tokens", type=int, default=4_000_000)
    args = ap.parse_args()
    if args.data_dump:
        data_dump(load_script(args.script), args)
        return

    torch.backends.cuda.matmul.allow_tf32 = False
    torch.backends.cudnn.allow_tf32 = False
    M = load_script(args.script)
    install_fixes(M, args.b3)
    os.makedirs(args.out, exist_ok=True)
    dev = torch.device("cuda")

    from huggingface_hub import hf_hub_download

    with open(hf_hub_download(args.tokenizer, "tokenizer.json"), "r", encoding="utf-8") as f:
        tokenizer_json = json.load(f)

    torch.manual_seed(1234)
    if args.full:
        cfg = dict(M.PRESETS["exp-hopf-moe-380m"])
        model = M.UorR4Model(49152, cfg, num_planes=1)
        state_npz(model, os.path.join(args.out, "init.npz"))
        M.export_uor_r4_binary(model, tokenizer_json, "uor-r4-exp/exp-hopf-moe-380m-deepseek",
                               os.path.join(args.out, "g3.uor-r4.bin"))
        return

    cfg = dict(TINY)
    model = M.UorR4Model(TINY_VOCAB, cfg, num_planes=1).to(dev).float()
    state_npz(model, os.path.join(args.out, "init.npz"))
    M.export_uor_r4_binary(model, tokenizer_json, "uor-r4-exp/parity-tiny", os.path.join(args.out, "g3.uor-r4.bin"))
    # A learnable stream (a bigram chain, 15% noise) so the 50-step loss curve is sensitive to gradients.
    rng = np.random.default_rng(7)
    n = (STEPS * ACCUM + 1) * B * (T + 1)
    noise = rng.integers(0, TINY_VOCAB, size=n)
    flip = rng.random(n) < 0.15
    tokens = np.empty(n, dtype=np.int64)
    tokens[0] = 0
    for i in range(1, n):
        tokens[i] = noise[i] if flip[i] else (tokens[i - 1] * 5 + 3) % TINY_VOCAB
    np.save(os.path.join(args.out, "tokens.npy"), tokens)

    # G1: one forward and backward on the first micro-batch.
    x, y = micro_batch(tokens, 0, dev)
    hidden = []
    logits, aux = model(x, hidden_out=hidden)
    ce = F.cross_entropy(logits.reshape(-1, TINY_VOCAB), y.reshape(-1))
    loss = ce + AUX * aux
    loss.backward()
    g1 = {"logits": logits.detach().cpu().numpy(), "ce": np.float32(ce.item()), "aux": np.float32(aux.item()),
          "loss": np.float32(loss.item())}
    for i, h in enumerate(hidden):
        g1[f"hidden.{i}"] = h.cpu().numpy()
    for k, p in model.named_parameters():
        g1[f"grad.{k}"] = (p.grad if p.grad is not None else torch.zeros_like(p)).detach().cpu().numpy()
    np.savez(os.path.join(args.out, "g1.npz"), **g1)

    # G2: STEPS optimizer steps from the same initial weights, the script's schedule and clipping.
    model.zero_grad(set_to_none=True)
    model.load_state_dict({k: torch.from_numpy(v).to(dev) for k, v in np.load(os.path.join(args.out, "init.npz")).items()})
    opt = torch.optim.AdamW(model.parameters(), lr=LR, weight_decay=0.1, betas=(0.9, 0.95))
    rows = []
    k = 0
    for step in range(1, STEPS + 1):
        lr = lr_at(step)
        for pg in opt.param_groups:
            pg["lr"] = lr
        opt.zero_grad(set_to_none=True)
        ce_s, aux_s = 0.0, 0.0
        for _ in range(ACCUM):
            x, y = micro_batch(tokens, k, dev)
            k += 1
            logits, aux = model(x)
            ce = F.cross_entropy(logits.reshape(-1, TINY_VOCAB), y.reshape(-1))
            ((ce + AUX * aux) / float(ACCUM)).backward()
            ce_s += float(ce.item()) / ACCUM
            aux_s += float(aux.item()) / ACCUM
        gn = float(torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0))
        opt.step()
        rows.append({"step": step, "lr": lr, "ce": ce_s, "aux": aux_s, "grad_norm": gn})
    with open(os.path.join(args.out, "g2.json"), "w") as f:
        json.dump({"cfg": cfg, "vocab": TINY_VOCAB, "batch": B, "seq": T, "accum": ACCUM, "steps": STEPS,
                   "lr": LR, "aux_coef": AUX, "b3": args.b3, "rows": rows}, f, indent=1)
    state_npz(model, os.path.join(args.out, "g2_final.npz"))
    print(f"[parity_ref] wrote {args.out}: ce0 {g1['ce']:.6f} aux0 {g1['aux']:.6f} final ce {rows[-1]['ce']:.6f}")


if __name__ == "__main__":
    main()
