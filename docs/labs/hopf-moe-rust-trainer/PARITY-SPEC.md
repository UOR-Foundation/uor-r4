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
  - **Thresholds set before the first run:** logits and every hidden state max|d| ≤ 1e-4; ce, aux and loss |d| ≤ 1e-4; every parameter gradient relative L2 ≤ 1e-3. Rust side: `hopf-parity g1` (`src/model.rs`, `src/ops.rs`, `src/attn.cu`). It reads `init.npz`, `tokens.npy`, `g1.npz` and `g2.json` from `parity_ref.py`.
  - **Result, 8 Dec 2026, wick RTX 4090:** `parity/tiny` (B3 off) → `G1 PASS`: logits 1.0e-7; hidden states ≤ 1e-8; loss within 1e-6; every gradient within rel 1.3e-5.
  - **First B3 run: FAIL, with one check over its bar.** On `parity/tiny-b3` the logits max|d| was 5.1e-4. Every other check passed: hidden states 9e-9, ce and loss 9.5e-7, aux exact, gradients within rel 3.6e-4 (worst is `embed`).
  - **Diagnosis:** only row 22 of 32 differs by more than 1e-5. That row's head input (the final rms, quantized to 6 bits) has one value whose |x|/scale lies 2.5e-6 levels from a rounding half-point; the next-closest row is 1.3e-4 levels away. Float noise of 1e-8 in the hidden state is enough to round that value one level differently in torch and in Rust. This is a near-tie, not a model difference.
  - **Amendment ("G1 tie rule", made after the first run and recorded as such):** with B3 on, a row whose head-input 6-bit rounding margin is below 1e-5 levels counts as a tie row. Tie rows are listed with their logit difference, and at most 2 may be excluded. Every other row must still meet 1e-4, and the gradients still cover every row with no exclusion.
  - **Result after the amendment:** `parity/tiny-b3` → `G1 PASS`. The 31 non-tie rows agree to 2.4e-7; tie row 22 is listed at 5.1e-4.
  - **Planted defect 1 (not a valid negative):** setting the amax share `c` to zero in `attn_bwd_q` still passes. At init the raw scores are near zero, so every u = 1 + (s−m)/16 is near 1. Because w = u¹⁶/Σu¹⁶ ignores a common scale of all the u values, the gradient through m nearly vanishes there.
  - **Planted defect 2:** dropping `− g` from `dw = (dp − g)/Z` in `attn_bwd_q` (`src/attn.cu`). Result: `grad.layers.0.k_proj.weight` fails at rel 1.2, and the failure spreads to `embed` (rel 4.4e-3) and to the experts of every layer. After the restore, `touch` and a rebuild: `G1 PASS` on tiny and tiny-b3.
- D (data): the Rust stream (`src/data.rs`) yields what `stream_text_records` + `tok.encode` yield, and resumes exactly from a saved state (B5). Reference: `parity_ref.py --data-dump --data /mnt/plexpool/uor-r4-corpus/donor-jsonl`. Rust: `hopf-parity data --dir DIR --tokenizer tokenizer.json`. Every check is exact equality.
  - D0: `random.Random(42)` (MT19937 `init_by_array`, `random()`, `getrandbits` rejection for `shuffle` and `choice`) matches CPython 3.14 on shuffle(225), 1,000 `random()` reprs, 200 `choice(9)` and shuffle(7), in that order.
  - D1: the first 4,000,000 token ids of the real corpus at a 5% tool mix match, with the same text count (1,693). Rust uses the `tokenizers` crate 0.23.2 (onig) on the same `tokenizer.json`; Python uses `tokenizers` 0.23.3.
  - D2: the 9 tool dialogues embedded in `src/studio_tools.json` (dumped from the script) are equal, and 400 texts of a three-file edge corpus at a 30% tool mix match across several epochs. The edge corpus covers blank lines, CRLF and bare CR, invalid JSON, invalid UTF-8, a BOM, `\x1c` and `\xa0` stripping, non-dict messages, non-string fields, reasoning, every schema branch and a nested directory.
  - D3: a stream stopped at text 137, saved as JSON and restored in a fresh process state continues identically. Micro-batches of 4×1025 tokens saved after 300 and restored match an uninterrupted run through batch 600; the state is 15.7 kB.
  - **Result, 8 Dec 2026, wick:** `DATA PASS`. Rust tokenizes at 1.13M tok/s on one thread.
  - **Planted defect:** blank lines draw a tool sample in `src/data.rs` (the script skips them before the draw). Result: `FAIL D2 edge texts … first difference Some(13)` and `FAIL D3 edge resume`. D1 still passes, because the real corpus has no blank lines; that is the reason for the edge corpus. After the restore: see the next line.
  - Not reproduced: Parquet input (the loader returns a typed error rather than skipping it), integers beyond 64 bits inside records, and `repr` escapes of rare non-printable characters inside list or dict fields. None occur in the donor-jsonl corpus, and D1 covers its head.
- G2: 50 steps on the same token stream: loss curves agree to 1e-3 per step.
- G3: the Rust exporter and the Python exporter on the same weights: byte-identical `.uor-r4.bin`.
  - **Result, 8 Dec 2026, wick:** `hopf-parity g3` (crate `uor-r4-hopf-train`, `src/export.rs`) against `parity_ref.py` dumps → `G3 PASS` on `parity/tiny` (1,851,604 bytes), `parity/tiny-b3` (1,851,604) and `parity/full` (exp-hopf-moe-380m random init, 154,415,300 bytes). Both sides use B4 (stored scale `max(mean|w|, 1e-6)`, `q = rint(w / scale)`). Rust reproduces numpy's reduction order (identity 0 plus one pairwise sum: 8 accumulators up to 128, halves on multiples of 8), its float32 `sig` and float64 `err`, and CPython `json.dumps` (separators, `ensure_ascii`, float `repr`).
  - **Planted defect 1 (not a valid negative):** dropping `n2 -= n2 % 8` in `numpy.rs` still passes. Every ternary tensor here has a power-of-two-rich element count, so its halves are already multiples of 8: the change is a no-op on these shapes, not a gate blind spot.
  - **Planted defect 2:** computing `sig` in float64 instead of numpy's float32 (`src/export.rs`). Result: `G3 FAIL … first difference at byte 8`, exit 1; the snr digits change the manifest length. After the restore and a rebuild: `G3 PASS` on tiny and full.
- G4: the CUDA popcount kernel reproduces the Studio's integer block sums exactly (planted defect: a wrong plane shift must fail it).
  - **Result, 8 Dec 2026, wick RTX 4090, CUDA 13.1 nvcc (`--fmad=false`, IEEE div):** `cargo test --release --features cuda` in `crates/uor-r4-hopf-train` → `g4_popcount` 4 passed, 0 failed. Bit-equal against the CPU reference `src/studio.rs`: weight bits, weight scales, dequantized weights, activation planes, activation scales, dequantized activations, every integer block sum, and the f32 outputs. The cases cover 64×256, 37×80 (ragged tail), 2048×1024, all-zero blocks, `-0.0`, rint ties, and a `1e30` activation. The CPU reference is itself checked against an f64 dot product of the dequantized values (`studio::tests`, 2 passed).
  - **Planted defect:** `block_dot` plane shift `<< j` → `<< (j + 1)` in `src/kernels.cu`. Command: the same command. Diagnostic: `block sum t0 m0 b1` assertion; 3 failed, 1 passed (the CPU-only ties test). After the restore, `touch src/kernels.cu` was needed: rsync kept the old mtime, so `rerun-if-changed` reused the defective PTX. Once rebuilt: 4 passed.
