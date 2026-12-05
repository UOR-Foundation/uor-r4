# ORDER: end-to-end-integration, claude-501 (workstream E, unit E6: vectorizable loop for the attention projections' lifting butterflies)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). Workstream E (owner, 5 Dec 15:27Z). PM coordinator brief 5 Dec 19:04Z: take the top remaining CPU hotspot after E2 and E3. claude-500 closed the trunk's 32-bit-lane shear as a speed negative. Not a bar, status or scope change.

## Why this hotspot

The profile of main `8e52586e` ([claude-500 evidence](../claude-500/evidence/perf-main-self.txt)) puts `attn_step_serve_v4::<PreparedAttn>` at 24.4% of self cycles. Its hot instructions are scalar: `add $0x4000; sar $0xf; cmp $-0x3fffff; cmovl`, which is `round_shift_q15`'s clamp one element at a time, and `cmp.rs` (clamp) alone is 7.5%.

E3's `PreparedLifting::forward_inplace` walks each stage with `while base < dim { for off in 0..stride { x[i], x[j] … pair_idx += 1 } }` and reads coefficients from 16-byte `(i64, i64)` tuples. LLVM does not vectorize that shape. The trunk's `PreparedButterflyV4` loop uses `chunks_exact_mut(block)` + `split_at_mut(stride)` over separate `i16` shear and beta arrays, and it does vectorize.

## Change

`PreparedLifting` stores `alphas: Vec<i16>` and `betas: Vec<i16>`. Betas fit, because `givens_beta_q15` is clamped to ±32767. Each stage runs as `for chunk in x.chunks_exact_mut(block) { let (lo, hi) = chunk.split_at_mut(stride); for off in 0..stride { … } }` with the same three `round_shift_q15` shears (i64 product, `+2^14`, `>> 15`, clamp to ±`ACT_CLAMP`, then a wrapping i32 add), in the same order within each pair.

Pairs within a stage touch disjoint elements, and the stages stay in order. So the result is bit-identical by construction. The length check and its error are kept. Nothing else changes: not the trunk, training, CUDA, the checkpoint, nor `LiftingButterfly`.

## Gates

1. **Parity:** the existing `prepared_projection_equals_reference` (102,048 vectors on extreme shear sets), `attn_prepared_projections_follow_a_rebuilt_model`, and `stage4_prepared_attention_matches_reference` (`UOR_R4_STAGE4`: 40,000 probes, 600 tokens `step == step_greedy`), plus the full `uor-r4-native-vector --features butterfly-research` suite. Run on Wick and the M1.
2. **Digest:** `replay-digest` on `stage4.uorbfy04` equals `b29b03cf…6286` at forced baseline, v3, v4 and auto on Wick, and on the M1.
3. **Negative gate:** swapping alpha and beta in the middle shear must fail gate 1's probe test. Recorded, then reverted.
4. **Asm:** the v4 `attn_step_serve_v4` gains vector clamps (`vpminsq`/`vpmaxsq`), counted against main.
5. **Speed (fair A/B):** main `8e52586e` against this branch, default release builds, 5 interleaved pairs of `bench-cpu --context 512 --gen 128 --runs 5` on Wick core 12, with load and Tctl logged. The bar is a median decode gain ≥ 1.05× on Wick **and ≥ 1.00× on the M1** (3 pairs; the M1 is the serving device).
6. No `unsafe`; `#![forbid(unsafe_code)]` stays.

A gate-5 miss with gates 1–4 green is a speed negative for this loop shape, recorded and not merged.

## Scope

- `crates/uor-r4-native-vector/src/butterfly_rotor.rs` (`PreparedLifting` only)
- `docs/loop/tasks/end-to-end-integration/claude-501/**`
- `docs/research/notebook/m4-serving.md` (one row)

Cost: $0 (Wick CPU, M1). Branch `claude/project-thread-nn04j7`.
