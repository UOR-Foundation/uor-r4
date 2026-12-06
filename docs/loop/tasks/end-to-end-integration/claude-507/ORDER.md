# ORDER: end-to-end-integration, claude-507 (workstream E, unit E12: exact fast integer divide and the RMSNorm sites)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). Coordinator 2026-12-05T22:38Z: "E12: RMSNorm sum_sq u128 -> u64 (prove < 2^54) and normaliser reciprocal-multiply, bit-identical gates as before, CPU and CUDA." This is not a bar, status or scope change for any milestone.

## What the count says (read before compute)

- **RMSNorm serial work is too small to matter on its own.** Thread 0 does one `isqrt_u128_nodiv` and one `div_u64_nodiv`, about 350 cycles, per vector. There are about 60 such vectors per token pass, about 21k cycles, while the fused kernel spends millions of cycles per token. Converting only the RMSNorm sites cannot move tok/s measurably.
- **The divide routine itself is the lever.** The kernel has no hardware divide. Every `div_u64_nodiv` is a shift-subtract loop of (quotient bit length) iterations, and lanes diverge on the trip count.
  - Remaining per-element callers include `unit_quat_wide_q15`: one isqrt and one `2^40/norm` divide, called 3× per quaternion = 384 per layer per token.
  - `stereographic_gate_q15_dev` makes 1–2 divides per quaternion, plus the PKM weights, the hierarchical gate, the kv floor-divides and the RMSNorm normalisers.

## Change

1. **`div_u64_fast(n, d)`, exact by construction:**
   - Normalise d. Seed a Q63 reciprocal from a 1,024-entry table built at compile time (`constexpr`), so no runtime divide.
   - Run Newton steps with 128-bit integer multiplies. Steps are chosen by the quotient width: 1 step to 20 bits, 2 to 40, 3 above.
   - Take the quotient as (n·R) >> (127 − s), then correct it with loops until q·d ≤ n < (q+1)·d. The 128-bit comparisons cannot overflow.
   - The correction loops make the result floor(n/d) for every input whatever the estimate's error. The estimate only sets how many correction turns run.
   - d = 0 returns 0, as `div_u64_nodiv` does.
   - It replaces every `div_u64_nodiv` call in `butterfly_kernels_v4.cu`. `div_u64_nodiv` stays as the reference.
2. **RMSNorm (coordinator's sites):**
   - `isqrt_u128_nodiv(mean_sq)` becomes `isqrt_u64_nodiv` when `mean_sq < 2^64`. Both return floor(√mean_sq), so the result is equal for every input.
   - The per-thread square sum goes from u128 to u64 where each thread adds at most 3 squares. An int32 square is at most 2^62, and 3·2^62 < 2^64, so this holds for any int32 input without relying on ACT_CLAMP. The cross-thread tree stays u128.
   - The "< 2^54 by ACT_CLAMP" route is not used, because it needs every caller's input to be clamped, which I have not proved.
   - The normaliser `2^40/rms` uses `div_u64_fast`.
3. **CPU:** the Rust reference already uses hardware `/` and `isqrt`, which are exact. It is unchanged, and it is the spot-check oracle.

## Gates (pre-registered)

| Gate | Check | Pass |
|---|---|---|
| G1 exhaustive (small) | `div_u64_fast` vs `div_u64_nodiv` for every (n, d) with n < 2^12, d < 2^12 | 0 mismatches |
| G2 exhaustive per site | every 2^40/r for r ∈ [1, 2^32); every gate z ∈ [1, 2^18] (g and dg) | 0 mismatches |
| G3 random | 2^32 random (n, d) pairs, drawn from a mix of widths 1–64 bits each, plus every power-of-two and ±1 edge | 0 mismatches |
| G4 training identity | claude-499 smoke argv at batch 64: A (main + claude-504) vs B (this unit), 3 pairs | loss 1,186,737 and model sha `79917e2c…` equal |
| G5 negative | B with the correction loops removed (estimate only) | G2 or G3 mismatches > 0, so the gates can fail |
| G6 PTX | the existing `ptx_scan` | no div, rem or rcp instruction |

- Speed: B ÷ A tok/s in each pair. There is no pass bar on speed. A gain under 3% is reported as no measurable gain.

## Compute

- The claude GPU pool pod `vast-64285608` (RTX 4090) for G1–G3 and G5, while Wick's card runs E11.
- G4 runs on whichever card is free first. Both arms of a pair run on the same card.
- About 1 h, about $1.
