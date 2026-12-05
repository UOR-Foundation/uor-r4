# ORDER: end-to-end-integration, claude-502 (workstream E, unit E8: the trunk's norm guard for the attention projections' lifting butterflies)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). Workstream E (owner, 5 Dec 15:27Z). PM coordinator brief 5 Dec 19:04Z. Not a bar, status or scope change.

## Why

- `attn_step_serve_v4` is 24.4% of serve cycles on main ([claude-500 profile](../claude-500/evidence/perf-main-self.txt)).
- claude-501 vectorized `PreparedLifting` with its per-shear clamp kept, and it got slower (0.96×).
- Its probe E7 showed that vectorization itself pays a lot in the trunk: a scalar trunk ran at 0.63×.
- The difference is that the trunk runs clamp-free behind a norm guard, while attention clamps every shear in 64-bit lanes.

## Change

`PreparedLifting::forward_inplace` computes `max_abs` and `norm2` of its input. When `stages <= 12`, `len <= 65536`, `max_abs <= ACT_CLAMP` and `norm2 <= (ACT_CLAMP/2)^2` all hold, it runs a clamp-free loop in the trunk's vectorizable shape (`chunks_exact_mut` + `split_at_mut`, `i16` alpha/beta arrays). Otherwise it runs the existing reference loop unchanged.

**Why the guarded branch equals the reference.** Each stage is a Givens rotation, so under the guard every intermediate stays below 2,969,500 < `ACT_CLAMP`. That bound is the one proved and relied on for `PreparedButterflyV4::forward_inplace_with_norm_body`. Since `|alpha| < 2^15`, every shear term is then smaller than `ACT_CLAMP`, so `round_shift_q15`'s clamp never fires, and no `i32` add can wrap.

E3 rejected reusing the trunk type because the two differ on the clamped branch. This unit takes only the guarded branch.

## Gates

1. **Parity:**
   - `prepared_projection_equals_reference`: 102,048 vectors, including norm² just either side of the guard, so both branches run.
   - The staleness test and the wrap-and-reset test.
   - `stage4_prepared_attention_matches_reference` (`UOR_R4_STAGE4`).
   - The full suite, on Wick and the M1.
2. **Digest:** `b29b03cf…6286` at forced baseline, v3, v4 and auto on Wick, and on the M1.
3. **Negative gates (two):**
   - (a) Drop the `+2^14` rounding term in the clamp-free middle shear.
   - (b) Loosen the guard (`norm2` bound ×16 and no `max_abs` bound).

   Each must fail the parity tests, then be reverted.
4. **Speed:** main `8e52586e` against this branch, 5 interleaved pairs on Wick core 12, same session. Bars: median ≥ 1.05× on Wick, and ≥ 1.00× on the M1 if measured on a quiet machine. Otherwise the M1 is reported as unresolved.
5. No `unsafe`.

## Scope

- `crates/uor-r4-native-vector/src/butterfly_rotor.rs` (`PreparedLifting` only)
- `docs/loop/tasks/end-to-end-integration/claude-502/**`
- `docs/research/notebook/m4-serving.md` (one row)

Cost: $0. Branch `claude/project-thread-nn04j7`.
