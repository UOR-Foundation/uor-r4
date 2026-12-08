# Hopf-MoE Rust trainer: parity spec against `train_uor_r4_gpu.py`

The reference is Casey's `train_uor_r4_gpu.py` (copy on wick: `~/uor-r4-train/train_uor_r4_gpu.orig.py`),
read against the Studio WebGPU kernels and `.uor-r4.bin` loader Casey supplied on 2026-12-08.
The Rust trainer must reproduce the script's model, data, loss, optimizer, schedule and export,
**except** for the bugs below, each of which is fixed on purpose and listed here so nothing
changes silently.

## Bugs in the reference (line numbers are the original script)

| # | Where | Defect | Effect | Fix in Rust (and in the Python reference, for parity tests) |
|---|---|---|---|---|
| B1 | `extract_record_text`, l.680 | The D87 donor JSONL keeps user turns in `messages` and the replies in `turns[i].{answer,reasoning}`. The script reads only `messages`. | Trains on prompts only: 0 assistant turns (checked on shard 0). | Interleave `messages[i]` with `turns[i]` as an assistant turn, reasoning in `<think>`. Already patched in the wick copy. |
| B2 | `UorR4Model.forward`, l.476 | Input lookup reads the **float** embedding; the head reads the ternary one. The Studio reads the ternary table for both (`signed_mag * blockScale`). | Every input token is served from a different vector than it was trained on. | Look up rows of `ste_quantize_z256(embed)` (STE), the same tensor the head uses. |
| B3 | `TernaryLinear.forward`, l.242 | Activations stay bf16/f32. The Studio quantizes every ternary layer's input to 6-bit sign-magnitude per 32-element block (`scale = maxAbs/63`, `q = min(63, round(|v|/scale))`). | About 40 dB SNR gap between training and serving. | Optional 6-bit per-32-block STE on each ternary layer's input, WGSL `round` = ties-to-even. Flag, A/B before choosing the default. |
| B4 | `ste_quantize_z256` l.227 vs `pack_ternary_z256_numpy` l.505 | Training rounds `w / scale`; the exporter rounds `w * (1/scale)`. | Weights near a rounding boundary can export as a different ternary value from the one trained. | One quantizer for training and export; the exporter writes the trainer's own packed bits. |
| B5 | `main`, resume path l.884 | `--resume` restores weights and step but restarts the corpus stream at the first file with the same seed. | A resumed run repeats data it has already seen. | Save the stream position (file order, file, byte offset, token buffer) in the checkpoint. |
| B6 | `HopfSparseMoe.forward` l.350 | `torch.where` per expert forces a device-to-host sync, 24 x 16 per pass; weights re-quantized at every call. | About 1-2% GPU math use; OOM at 4 x 1024 without checkpointing. | Performance only: one grouped dispatch, quantize once per optimizer step. |

## Kept as in the reference (design choices, not bugs)

- Loss on every token, prompts and Studio tool examples included (no response mask).
- `--mix-studio-tools 0.05`, the nine ChatML tool dialogues, `random.Random(42)` file order.
- AdamW (0.9, 0.95), weight decay 0.1 on every parameter, clip 1.0, warmup `min(400, max(10, steps//20))`, cosine to 0.1 x lr.
- Aux loss: `E * sum(frac_tokens * mean(tsallis16(all logits)))`, averaged over layers, coefficient 0.01.
- Attention: half-split RoPE theta 10000, `scores / sqrt(head_dim)`, causal fill -1e4, Tsallis-16, GQA by repeat.
- Router: `router(x) + hopf_bias . q(token, pos)`, top-2 on logits, Tsallis-16 over the chosen values.
- Export: UOR4 v2, tensor order `embed, final_norm, l{i}.in_norm, post_norm, q, k, v, o, router, hopf_bias, e{e}.gate/up/down`, tied head (no `lm_head`).

## Answered by the owner (8 Dec 2026)

- Q1: the Studio's `computeHopfRouterQuat(tokenId, pos)` now computes `compute_token_hopf_s3` exactly (`tok = id & 4095`; `eta = π/2·frac(tok·0.61803398875 + pos·0.03125)`, `xi1 = 2π·frac(tok·0.38196601125 + pos·0.078125)`, `xi2 = 2π·frac(tok·0.23606797750 + pos·0.125)`; `[cos eta·cos xi1, cos eta·sin xi1, sin eta·cos xi2, sin eta·sin xi2]` rounded to f32). No sequential quaternion scan.
- Q2: only the inputs to the q/k/v projections and to `oProj` are 6-bit quantized. Q, K, V, half-split RoPE (theta 10000), the KV cache, the score dot products and the weighted V sum are FP32. Scores are `dot(q,k)/sqrt(head_dim)` over the causal prefix, then Q15 integer Tsallis-16 (`d = s - max`; when `d > -16`, `v = clamp(32768 + round(d·2048), ·, 32768)`, squared four times with `>>15`).

## Parity gates

- G1: same initial weights and same batch: Rust and Python forward logits agree to f32 tolerance (B2/B3 fixes applied on both sides), loss equal to 1e-4.
- G2: 50 steps on the same token stream: loss curves agree to 1e-3 per step.
- G3: the Rust exporter and the Python exporter on the same weights: byte-identical `.uor-r4.bin`.
  - **Result, 8 Dec 2026, wick:** `hopf-parity g3` (crate `uor-r4-hopf-train`, `src/export.rs`) against `parity_ref.py` dumps → `G3 PASS` on `parity/tiny` (1,851,604 bytes), `parity/tiny-b3` (1,851,604) and `parity/full` (exp-hopf-moe-380m random init, 154,415,300 bytes). Both sides use B4 (stored scale `max(mean|w|, 1e-6)`, `q = rint(w / scale)`). Rust reproduces numpy's reduction order (identity 0 plus one pairwise sum: 8 accumulators up to 128, halves on multiples of 8), its float32 `sig` and float64 `err`, and CPython `json.dumps` (separators, `ensure_ascii`, float `repr`).
  - **Planted defect 1 (not a valid negative):** dropping `n2 -= n2 % 8` in `numpy.rs` still passes. Every ternary tensor here has a power-of-two-rich element count, so its halves are already multiples of 8: the change is a no-op on these shapes, not a gate blind spot.
  - **Planted defect 2:** computing `sig` in float64 instead of numpy's float32 (`src/export.rs`). Result: `G3 FAIL … first difference at byte 8`, exit 1; the snr digits change the manifest length. After the restore and a rebuild: `G3 PASS` on tiny and full.
- G4: the CUDA popcount kernel reproduces the Studio's integer block sums exactly (planted defect: a wrong plane shift must fail it).
  - **Result, 8 Dec 2026, wick RTX 4090, CUDA 13.1 nvcc (`--fmad=false`, IEEE div):** `cargo test --release --features cuda` in `crates/uor-r4-hopf-train` → `g4_popcount` 4 passed, 0 failed. Bit-equal against the CPU reference `src/studio.rs`: weight bits, weight scales, dequantized weights, activation planes, activation scales, dequantized activations, every integer block sum, and the f32 outputs. The cases cover 64×256, 37×80 (ragged tail), 2048×1024, all-zero blocks, `-0.0`, rint ties, and a `1e30` activation. The CPU reference is itself checked against an f64 dot product of the dequantized values (`studio::tests`, 2 passed).
  - **Planted defect:** `block_dot` plane shift `<< j` → `<< (j + 1)` in `src/kernels.cu`. Command: the same command. Diagnostic: `block sum t0 m0 b1` assertion; 3 failed, 1 passed (the CPU-only ties test). After the restore, `touch src/kernels.cu` was needed: rsync kept the old mtime, so `rerun-if-changed` reused the defective PTX. Once rebuilt: 4 passed.
