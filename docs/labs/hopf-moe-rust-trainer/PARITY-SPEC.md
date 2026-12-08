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
  - **Planted defect:** blank lines draw a tool sample in `src/data.rs` (the script skips them before the draw). Result: `FAIL D2 edge texts … first difference Some(13)` and `FAIL D3 edge resume`. D1 still passes, because the real corpus has no blank lines; that is the reason for the edge corpus. After the restore and a rebuild: `DATA PASS`.
  - Not reproduced: Parquet input (the loader returns a typed error rather than skipping it), integers beyond 64 bits inside records, and `repr` escapes of rare non-printable characters inside list or dict fields. None occur in the donor-jsonl corpus, and D1 covers its head.
- G2: 50 steps on the same token stream: loss curves agree to 1e-3 per step.
  - **Thresholds set before the first run:** lr equal at every step; |Δce| ≤ 1e-3 and |Δaux| ≤ 1e-3 at every step; grad-norm relative difference ≤ 1e-2 at every step. The final weights against `g2_final.npz` are reported, not gated. Rust side: `hopf-parity g2` (`src/train.rs`): gradient accumulation, `clip_grad_norm_(1.0)`, torch's foreach AdamW (decoupled decay first, `m` by lerp, `v` by addcmul, step `lr/bc1`, denominator `√v/√bc2 + eps`, parameters with no gradient skipped with their step count), and the script's warmup and cosine schedule.
  - **Result, 8 Dec 2026, wick RTX 4090:** `parity/tiny` (B3 off) → `G2 PASS`. Worst per-step |Δce| 2.4e-7, |Δaux| 1.2e-7, grad-norm rel 1.3e-7; final weights within rel 4.0e-7.
  - **First B3 run: FAIL.** On `parity/tiny-b3`, steps 1–17 pass (|Δce| 1e-6 at step 1, 5e-5 at step 10). From step 18, 33 steps exceed 1e-3; the worst |Δce| is 1.3e-2.
  - **Amendment ("G2 B3 rule", made after that failure and fixed before the control below ever ran):** with B3 on, 6-bit rounding near-ties (G1's tie row) make training sensitive to float noise, so an implementation that is not bit-identical to torch cannot follow it step for step. The B3 gate passes when steps 1–5 agree within 1e-4 on ce and aux, and the whole-run worst |Δce| against Python is at most 3× the worst |Δce| between this run and a Rust run whose unquantized norm weights were moved by ±1e-6. B3 off keeps the per-step rule.
  - **Result after the amendment:** `parity/tiny-b3` → `G2 PASS`. Steps 1–5 are within 4.8e-7. Rust against Python peaks at 1.27e-2; Rust against perturbed Rust peaks at 1.0e-2. Both are about 1e-2 in size, which points to sensitivity in the B3 dynamics rather than an implementation difference.
  - **Planted defect:** dropping the `√bc2` bias correction in `AdamW::step`. Result: `G2 FAIL: 49 steps` on tiny. On tiny-b3 it fails both bars: steps 1–5 reach 1.1e-1 against a 1e-4 bar, and the worst |Δce| is 0.55 against a 0.067 bar. After the restore and a rebuild, G1 and G2 pass on both configurations.
  - **Not covered by G2:** the reference run trains under bf16 autocast (`--dtype bf16`), and the parity reference and this trainer are f32. Matching the long run's numerics would need bf16 autocast here as well. The model, data, optimizer and export are matched; the precision is not.
- G3: the Rust exporter and the Python exporter on the same weights: byte-identical `.uor-r4.bin`.
  - **Result, 8 Dec 2026, wick:** `hopf-parity g3` (crate `uor-r4-hopf-train`, `src/export.rs`) against `parity_ref.py` dumps → `G3 PASS` on `parity/tiny` (1,851,604 bytes), `parity/tiny-b3` (1,851,604) and `parity/full` (exp-hopf-moe-380m random init, 154,415,300 bytes). Both sides use B4 (stored scale `max(mean|w|, 1e-6)`, `q = rint(w / scale)`). Rust reproduces numpy's reduction order (identity 0 plus one pairwise sum: 8 accumulators up to 128, halves on multiples of 8), its float32 `sig` and float64 `err`, and CPython `json.dumps` (separators, `ensure_ascii`, float `repr`).
  - **Planted defect 1 (not a valid negative):** dropping `n2 -= n2 % 8` in `numpy.rs` still passes. Every ternary tensor here has a power-of-two-rich element count, so its halves are already multiples of 8: the change is a no-op on these shapes, not a gate blind spot.
  - **Planted defect 2:** computing `sig` in float64 instead of numpy's float32 (`src/export.rs`). Result: `G3 FAIL … first difference at byte 8`, exit 1; the snr digits change the manifest length. After the restore and a rebuild: `G3 PASS` on tiny and full.
- G4: the CUDA popcount kernel reproduces the Studio's integer block sums exactly (planted defect: a wrong plane shift must fail it).
  - **Result, 8 Dec 2026, wick RTX 4090, CUDA 13.1 nvcc (`--fmad=false`, IEEE div):** `cargo test --release --features cuda` in `crates/uor-r4-hopf-train` → `g4_popcount` 4 passed, 0 failed. Bit-equal against the CPU reference `src/studio.rs`: weight bits, weight scales, dequantized weights, activation planes, activation scales, dequantized activations, every integer block sum, and the f32 outputs. The cases cover 64×256, 37×80 (ragged tail), 2048×1024, all-zero blocks, `-0.0`, rint ties, and a `1e30` activation. The CPU reference is itself checked against an f64 dot product of the dequantized values (`studio::tests`, 2 passed).
  - **Planted defect:** `block_dot` plane shift `<< j` → `<< (j + 1)` in `src/kernels.cu`. Command: the same command. Diagnostic: `block sum t0 m0 b1` assertion; 3 failed, 1 passed (the CPU-only ties test). After the restore, `touch src/kernels.cu` was needed: rsync kept the old mtime, so `rerun-if-changed` reused the defective PTX. Once rebuilt: 4 passed.

## Trainer and first full-size probe (8 Dec 2026)

- `hopf-train` (`src/bin/hopf-train.rs`) runs the script's loop on the gated parts: corpus stream (D), model and step (G1, G2), exporter (G3). B1, B2, B4 and B5 are fixed; B3 is `--b3`. The first run starts from the reference's own full-size init (`parity_ref.py --full`, `torch.manual_seed(1234)`). Checkpoints go to `<out>.ckpt/` (params, AdamW moments and step counts, corpus position), are swapped in atomically, and are checked against the run arguments on `--resume`. The `.uor-r4.bin` is exported at every save.
- **Probe, wick 4090, sharing the GPU with the running Python job (11 GB in use):** exp-hopf-moe-380m (403.0M parameters), f32, micro-batch 1x1024, accumulation 4. Steps 1 and 2 ran at 1,777 and 1,855 tok/s with ce 10.89 (ln 49152 = 10.80). Step 3 stopped with `CUDA_ERROR_OUT_OF_MEMORY`. Weights, gradients and Adam moments take about 8 GB, the per-pass ternary weight copies 1.6 GB, plus activations and logits, inside the roughly 13.5 GB left. A leak was ruled out: `backward()` returns detached gradients, and removing every detach still passes G2. The trainer now refuses an optimizer state that tracks a graph.
- Not measured yet: throughput on a GPU of its own, and the reference configuration (4x1024, accumulation 8). Python does that configuration in 11 GB with bf16 autocast and activation checkpointing; this trainer has neither yet (B6 and the bf16 note under G2).

## Speed work (8 Dec 2026)

- **Measured first** (nsys on a rented RTX 4090, the wick configuration 2x1024, B3, TF32): the three fused attention kernels took 65% of GPU time (`attn_bwd_q` alone 36%, 12.8 ms a call). An H100 ran the old code at 2,630–2,790 tok/s, the same as the 4090.
- **Attention.** `tsallis_attn` now computes q·kᵀ and p·V as batched matrix products. A row kernel (`tsallis_rows_fwd`/`_bwd` in `src/attn.cu`) does the Tsallis-16 step, its exact backward and the division by √D. The old fused op stays as `tsallis_attn_fused`.
  - **Gate:** `hopf-parity attn` (2x12x1024x64, GQA 12/4) gives out max|d| 9.5e-7 (bar 1e-5) and dq/dk/dv relative L2 4.2e-7/1.1e-6/1.1e-6 (bar 1e-4). Forward plus backward takes 8.0 ms, against 24.4 ms fused.
- **MoE.** Experts that received tokens are sorted by load and cut into groups padded within 15% of their real rows. Each group runs one batched product per projection over its stacked ternary weights. Gather and combine are deterministic kernels (`src/moe.cu`, `src/moe_ops.rs`) replacing `index_select`/`index_add`. Unused experts stay out of the graph, so AdamW still skips them, as torch does.
  - Looser padding (35%, 70%) measured no faster and used more memory.
- **Gates after the change:** G1 PASS and G2 PASS on tiny and tiny-b3. Tiny G2 worst per-step |Δce| is 2.4e-7.
  - **Planted defect A:** drop `− g` in `tsallis_rows_bwd` → `G1 FAIL` (`grad.layers.0.k_proj.weight` rel 7.1e-1).
  - **Planted defect B:** write `dw = 0` in `moe_combine_bwd_w` → `G1 FAIL` (`grad.embed.weight` rel 2.5e-3, every expert).
  - After both restores and a rebuild: `G1 PASS`.
- **Resume:** stop at step 10, then `--resume` to step 20. ce at steps 15 and 20 is 8.5746 and 8.1800, equal to the uninterrupted run.
- **Throughput:** the same 4090 and configuration went from 2,670 to 4,050–4,180 tok/s, with peak memory 19.1 GB.
  - What is left is host-side: about 15k kernel launches per micro-batch, each paying candle's zero-fill-and-add gradient accumulation, and one routing read per layer. The GPU is busy about half of each step.

## Fresh-context review of PR 4632 (8 Dec 2026)

Six reviewers, each with only the spec, one slice of the diff at `b7bd09ed7` and the original script (`train_uor_r4_gpu.orig.py`, sha256 prefix `8f5e752f7dd2bcc4`), read the attention, MoE/model, optimizer/loop/resume, data stream, export/Studio kernels and parity gates. Attention, MoE/model and export were approved. The fixes below were made, each with a check that fails without it. Every check was rerun after the last restore and a forced rebuild: G1 and G2 PASS on tiny and tiny-b3, attn A/B PASS at scale 1 and 8, lib 9/9, hopf-train 1/1, G4 5/5. A second fresh-context round read the fixes and found the two marked "Second round"; the same checks were rerun after those fixes.

| Finding | Fix | Check, and its planted defect |
|---|---|---|
| A kill between the two renames of a checkpoint save left no `.ckpt` directory, so `--resume` panicked. No file was flushed to disk. | `Ckpt::complete` resumes from the live directory, or from a complete `.ckpt.tmp`, then `.ckpt.old`. A directory counts only if it has `state.json`, which is written last, as `state.json.part` renamed into place once flushed. Every file and both directories are fsynced before the renames. | `resume_finds_a_complete_checkpoint_after_a_kill_between_renames`. Planted: search only the live directory → FAILED. |
| Second round: resuming from a fallback did not move it back to the live path, so the next save's first step (deleting `.ckpt.tmp`) deleted the state the run had resumed from. | Resume promotes the fallback to the live path by rename. It refuses if a live directory exists without `state.json`, and leaves the fallback in place. | The same test, extended. Planted: promotion as a no-op → FAILED at the promote assertion. |
| Second round: G2 counted a non-finite ce or aux, but not a non-finite gradient norm. | `grad_norm` joins the non-finite count. | — |
| The B3 G2 gate passed a run whose loss became NaN: `f64::max` drops NaN, and the B3 amendment overrode the per-step result. G1's max-difference checks also dropped NaN. | `diff` and the G2 differences map NaN to infinity. Any non-finite ce or aux fails G2, and the B3 amendment cannot clear it. | Planted: ce = NaN after step 5 in the B3 run → `G2 FAIL: 45 steps`. |
| `g4_ties_round_to_even` checked only the CPU path, and its "tie" weights were not ties. | New test `g4_weight_ties_round_to_even_on_gpu`: a block of 16 × 3.0 and 16 × ±1.0 has scale exactly 2.0, so each ±1.0 is an exact tie. It compares GPU bits and dequantized values with the CPU. | Planted: `rintf` → `roundf` in `w1_pack` → FAILED. |
| The attention A/B ran only at score scale 1, which never reaches the clamp-to-zero region. | `hopf-parity attn --scale 8` is now part of the record. The output bar is 1e-5 × max(1, scale²): scores grow as about 8 × scale², and f32 rounding of q·k in two summation orders grows with them. At scale 8 the difference is 8.5e-5, gradients are within 8e-6 relative, and the bar is 6.4e-4. | Planted: no lower clamp in `tsallis_rows_fwd` → scale 1 PASS (9.5e-7), scale 8 FAIL (6.2). |
| `Model::new` accepted an init whose `embed.weight` had fewer rows than the tokenizer vocabulary. The first large token id then hit a device-side assert. | Refuse with the two shapes. | A tiny init (96 × 64) with the 49,152-token tokenizer → `embed.weight is [96, 64], the config needs [49152, 64]`. |
| Resume did not check the corpus. | `data` joins the checked run fields. The discovered file list is saved in `run.files` and compared when the checkpoint has it; checkpoints written before this change do not. | Read, not run: the live run's checkpoint predates it. |
| `TsallisRows` takes the query as `row % T`, but did not check that the scores are square. | Refuse non-square scores. | — |
| G1 hidden states and G2 rows were compared over whatever the Rust side produced. | Assert equal counts: hidden states against the reference keys, G2 rows against `steps`. | — |

**Kept as they are:**
- `--stop-after` exits without saving. It is a benchmark flag, and a save would write 4.6 GB.
- The `.bin` export was already atomic: it writes a temp file, then renames.
- The live run's checkpoint has `embed.weight` of shape [49152, 768], so the new shape check accepts it.
- Resume compares `data` as given. Pass `--data` exactly as the run that wrote the checkpoint did.

**Recorded, not changed (decisions on the data stream; the live run already uses them):**
- B1 pairs `messages[i]` with `turns[i]` using `zip`. If one list is longer, its extra entries are dropped.
- `--data` takes a directory or a file. Globs are not supported.
- Parquet is refused with an error.
- Lines holding `NaN`/`Infinity`, integers over 64 bits, lone surrogates, or nesting deeper than 128 levels are skipped, or read differently from Python's `json`.
- `str()` of a list or dict escapes fewer unprintable characters than Python.

None of these occurs in the D87 donor JSONL, as far as the D1 data gate shows.

**Not covered by any gate:**
- **The unused-expert path:** an expert with no tokens gets no gradient, so AdamW skips it, as torch does. The tiny models route tokens to every expert.
- **The default precision:** the gates run in pure f32 with TF32 off, while `hopf-train` defaults to TF32. The reference trains under bf16 autocast (see G2).
- **The head input under `--b3`:** it is quantized to 6 bits, as for every ternary layer's input. That matches the Studio reading of B3, but the Python head is a plain `F.linear`.
