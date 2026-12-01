# Order: Gate 1 `UORBFY04` `D=1024` M1 Serving Speedup & Forensic X-Ray (`antigravity-8`)

Lab: antigravity. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #4064 and #2030.

- **Prior unit:** `antigravity-7` (PR `#23`, `67ab3ca40`) cleared `SHEET.md` §4 Rule (d) on Arm 1 (`D=512 L=10`, `20.40 MB`, `1,163 tok/s` M1, `2.1070 BPB` `chat-v0-p2`, `2.3298` `E1_all`, `33/200` E2 EOS), while Arm 2 (`D=1024 L=6`, `21.73 MB`) beat Arm 1 by `-0.070..-0.074 BPB` (`2.0374` / St2 `2.0340 BPB`, `2.2562` `E1_all`, `2.2132` `E1_nov`, `24/82` `gold_eos`) yet measured `947 tok/s` (`< 1,000`) on M1 under host load (`9.6–16.8`). Both arms still looped in E2 (`880‰/890‰`), scored `E3 = 0/128` & `E4 = 0/100`, and showed lower `shuf_delta` (`+5,317/+3,972` vs `a6` `+11,162`).
- **Charter & Compute:** `$0.00` GPU (CPU-only local Apple M1 + `DEV-tune` read-only analysis; `0` pods; sealed `dev-test.*` NEVER opened). `CHARTER.md` §3.1–§3.7 & D85: pure integer, `#![forbid(unsafe_code)]`, `0` float/squashing/matmul, `0` steady-state heap allocs, `0`-diff vs `ButterflyV4Model::step()` and RTX 5090 `sm_120` fixtures.

## Scope

- `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`
- `docs/loop/tasks/end-to-end-integration/antigravity-8/**`
- `docs/roadmap/items/end-to-end-integration.md`
- `docs/research/notebook/m4-serving.md`

## Plan

1. **Bit-Identical `ButterflyV4Prepared` `D=1024` M1 Speedup (`butterfly_rotor_v4.rs`):**
   - Store `PreparedButterflyV4` precomputed `betas` in compact `Vec<i16>` (`2×` less L1/L2 traffic; exact `i32` fallback if any shear yields `|beta| > 32767`).
   - Replace the `norm2 <= SAFE_NORM2` fallback (which misses almost all `D=1024` activations and calls `#[inline(never)] forward_inplace_clamped`) with an inlined, stage-`0..2`-unrolled, 4-wide vectorizable clamped butterfly path; switch `8`-tap `shift_mix` to contiguous outer-tap/inner-dim accumulation; add exact `i64` fast path in `rmsnorm_fast_into_v4` (`rms >= 2048 && max_abs <= ACT_CLAMP`, fallback `i128`); and unroll `head_dot` (8-wide, 4-row batched) + PKM key dots (4-wide).
   - Verify `0` diffs vs `step()` (incl. high-norm & extreme-shear cases) and both sealed RTX 5090 `sm_120` fixtures, and re-bench both trained `.uorbfy04` artifacts on single-core Apple M1 (`/usr/bin/time -l`, `7`-run median, `2,048` ctx, `128` gen) targeting `>= 1,200 tok/s` on `D=1024 L=6`.
2. **Rust-Native Forensic X-Ray of Both Trained `UORBFY04` Artifacts (`antigravity-8/v4-xray/`, `$0.00` GPU):**
   - **Weight census:** RMS/max/saturation, `cos(embeddings, readout_emb)`, `coarse_centroids` RMS by cell `0..63`, `shift_mix` taps `0..7`, `gate_bias` & live gate `g(z)` per layer, `8`-head PKM slot usage/entropy, `ReGLU` sparsity, and `head_proj_{coarse,fine}` norms.
   - **Exact mechanism ablations on `DEV-tune` (`256` recs, `dev-test.*` refused):** intact vs zeroed `{S³ carry, shift_mix taps 1..7, ReGLU FFN, 8-head PKM, head_proj_coarse, head_proj_fine}` reporting `E1_all`, `E1_nov`, `shuf_delta`, and `gold_eos`.
   - **E2 loop & E3 (`m2-fresh256`) failure autopsy:** coarse vs fine opening error breakdown, EOS rank/mass trajectory on looping replies, and decoded traces to prescribe `antigravity-9`.

## Done-Check

- `uor-r4-native-vector` & `v4-xray` tests/clippy/WASM32/ratchets PASS; `0`-diff Apple M1 `bench-cpu` verified on both `.uorbfy04` artifacts; full X-ray JSON committed & `REPORT.md` (negatives first) maps to `antigravity-9`; `uor-harness loop pr-check --pr <N>` PASS; fresh-context `pro` review `APPROVE`; merged and verified on fresh `main`.

## Stop List

- `$0.00` GPU (`0` pods); NEVER open `dev-test.*`; NEVER add `unsafe`, float, squashing, or matmul; NEVER commit binaries or corpora.
