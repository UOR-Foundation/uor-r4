# ORDER: end-to-end-integration, claude-500 (workstream E, unit E5: trunk butterfly shear in 32-bit lanes)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). Workstream E (owner, 5 Dec 15:27Z: "we should always be optimizing our training to be faster, same with our testing and serving"). PM coordinator brief 5 Dec 19:04Z: profile main after E2 and E3, then take the top remaining CPU hotspot. Not a bar, status or scope change.

## Why this hotspot

I profiled main `8e52586e` on Wick, core 12, with `perf record` over `bench-cpu --context 512 --gen 128` on the Stage 2 snapshot `stage4.uorbfy04`. That run decoded at 1,596 tok/s. Self time ([evidence/perf-main-self.txt](evidence/perf-main-self.txt)):

| Symbol | Share |
|---|---|
| `PreparedButterflyV4::forward_inplace_with_norm_v4` (trunk butterflies) | 45.6% |
| `attn_step_serve_v4::<PreparedAttn>` | 24.4% |
| `ButterflyV4Prepared::step_greedy_v4` (norms, ReGLU, PKM and the head, inlined) | 13.7% |
| `LiftingButterfly::forward_inplace_v4` | 7.5% |
| `int_sqrt::u64` | 2.9% |

The trunk butterflies are still the largest share. Their inner operation is a Q15 shear, `((alpha * b + 2^14) >> 15) as i32`, with `alpha: i16` and `b: i32`, done in 64-bit lanes. AVX-512 holds 8 such lanes per register, and NEON holds 2.

## Change

A helper, `shear_q15_i32(alpha, b)`, computes the same value in 32-bit lanes (16 per AVX-512 register, 4 per NEON register). It splits `b = bh * 2^16 + bl`, with `bh = b >> 16` (arithmetic) and `bl = b & 0xFFFF`, and returns `2 * alpha * bh + ((alpha * bl + 2^14) >> 15)`, using wrapping `i32` arithmetic.

**Why it equals the reference for every `alpha: i16` and `b: i32`:**
- Bounds:
  - `|alpha * bl| <= 32768 * 65535 < 2^31`;
  - `alpha * bl + 2^14 <= 32767 * 65535 + 16384 = 2,147,401,729 < 2^31 - 1`, and is at least `-32768 * 65535 + 16384 > -2^31`.
  - So the low term is exact in `i32`, and its shift is an exact floor.
- Since `alpha * bh * 2^16` is a multiple of `2^15`, `floor((alpha*bh*2^16 + alpha*bl + 2^14) / 2^15) = 2*alpha*bh + floor((alpha*bl + 2^14) / 2^15)` in the integers.
- The reference truncates that integer to `i32`, which is the integer mod `2^32`. Wrapping `i32` adds and multiplies are exact mod `2^32`. The two results are therefore equal bit for bit, including when the reference's value overflows `i32`.

Scope: the trunk's unclamped path only (`forward_inplace_noclamp`, stages 0 to S−1). The clamped path, the attention projections and `LiftingButterfly` are left as they are. If this unit passes, they are the next step.

## Gates

1. **Identity test (new):** every `alpha` in `i16` (65,536 values) times 64 edge `b` values (0, ±1, ±2^14, ±(2^15±1), ±(2^16±1), ±2^22, `i32::MIN`, `i32::MAX`, …), plus 4,000,000 random `(alpha, b)` pairs over the full ranges. The helper must equal the i64 reference on every pair.
2. **Trunk parity:** the existing simd-level tests (direct calls of every level), the stage4 test (`UOR_R4_STAGE4`: 40,000 probes and 600 tokens, `step == step_greedy`), and the full `uor-r4-native-vector --features butterfly-research` suite, on Wick (x86, v4) and the M1 (aarch64).
3. **Digest:** `replay-digest` on the Stage 2 snapshot equals `b29b03cfc285ad2faf2ad61b09e3fadde3498c77ceb92849ca152e76188de286` at forced `baseline`, `v3`, `v4` and auto on Wick, and on the M1.
4. **Negative gate:** dropping the `+2^14` rounding term, or using a logical shift for `bh`, must fail gate 1 and the trunk tests. The sabotage is recorded and then reverted.
5. **Speed (fair A/B):** the main `8e52586e` binary against this branch's binary, both default release builds with empty `RUSTFLAGS`. Five interleaved pairs of `bench-cpu --context 512 --gen 128 --runs 5` on core 12 in one session, with load and Tctl logged per run. The bar is a median decode gain of ≥ 1.10×. The M1 gets 3 interleaved pairs, reported with no bar.
6. `#![forbid(unsafe_code)]` stays in the butterfly modules, and no `unsafe` is added.

A miss on gate 5 with gates 1 to 4 green is a speed negative for this form of the shear, not for the mechanism. It is recorded and not merged.

## Scope

- `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`
- `docs/loop/tasks/end-to-end-integration/claude-500/**`
- `docs/research/notebook/m4-serving.md` (one row)

Cost: $0 (Wick CPU, M1). Branch `claude/project-thread-nn04j7`.
