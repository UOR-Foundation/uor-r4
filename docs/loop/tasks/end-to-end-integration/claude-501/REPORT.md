# REPORT: end-to-end-integration, claude-501 (workstream E, unit E6: vectorizable loop for the attention projections' lifting butterflies): **SPEED NEGATIVE ON WICK, NOT MERGED.** The loop now vectorizes and stays bit-identical, but Wick serve decode goes from 1,593 to 1,533 tok/s (0.96×, bar ≥ 1.05×). The M1 reads 1,222 → 1,262 (1.03×) under heavy background load. The code is kept as a patch in [evidence/](evidence/e6-vector-lifting.patch.txt) and is not in the PR.

## What did not work, first

- **Wick: slower in every pair.** Over 5 interleaved pairs on core 12, main ran 1,564 / 1,591 / 1,622 / 1,595 / 1,593 and E6 ran 1,537 / 1,527 / 1,533 / 1,532 / 1,533. Prefill(512) medians went from 309 to 321 ms. Load was 3.8, and Tctl was 70–83 °C, hotter than the claude-500 session ([speed-ab.log](evidence/speed-ab.log)).
- **The asm shows the change did what it meant to, and the vector form is the slower one.** Over the first 24 KB of `attn_step_serve_v4`, main has 11 `vpmuldq`, 47 `vpminsq`/`vpmaxsq` and 17 `cmovl`. E6 has 58 `vpmuldq`, 68/69 `vpminsq`/`vpmaxsq` and 14 `cmovl` ([asm.txt](evidence/asm.txt)).
  - So the scalar `imul` + `cmov` shear beat its 8-lane AVX-512 i64 form on Zen 5.
  - Classification: mechanism (this loop shape on this CPU), not instrument.
- **The M1 number is weak.** The Mac's load average was 21–24 while it ran, mostly Spotlight indexing (`mds_stores` at 88% CPU) and other apps. Across 8 interleaved pairs the medians were 1,222 against 1,262. E6 won 5 of 8, and the spread within each arm was 240–310 tok/s ([m1-ab.log](evidence/m1-ab.log)). That meets the M1 bar of ≥ 1.00× on paper, but this instrument cannot resolve a 3% difference.
- **What the two negatives together say, read with probe E7 below.** claude-500's 32-bit lanes cost twice the multiplies. Here the vector loop clamps every shear in 64-bit lanes. Probe E7 shows that vectorization itself still pays heavily in the trunk. So the cost is the per-shear clamp, not the vector lanes.

## What changed

Nothing from this unit is merged as code. The E6 loop (`PreparedLifting` storing `i16` alpha/beta and iterating with `chunks_exact_mut` + `split_at_mut`, clamp kept) was measured and then reverted. Its patch is [evidence/e6-vector-lifting.patch.txt](evidence/e6-vector-lifting.patch.txt). The E7 probe patch is [evidence/e7-scalar-trunk-probe.patch.txt](evidence/e7-scalar-trunk-probe.patch.txt). This PR carries only the docs and evidence.

## Measurements

Wick, core 12, `bench-cpu --context 512 --gen 128 --runs 5`, 5 interleaved pairs: main median 1,593 against E6 median 1,533 decode tok/s (0.96×), with prefill(512) 309 → 321 ms. M1, 8 pairs under load: 1,222 → 1,262 (unresolved). Per-pair values are under "What did not work, first" and in the logs. Probe E7 is below.

## Checks run at the head

| Check | Result |
|---|---|
| Full `uor-r4-native-vector --features butterfly-research` with `UOR_R4_STAGE4` (Wick) | 156 passed, 0 failed; levels tested baseline, v3, v4; stage4 40,000 probes and 600 tokens `step == step_greedy` |
| Full suite on the M1 (without `UOR_R4_STAGE4`) | 155 passed |
| `replay-digest`, forced baseline / v3 / v4 / auto (Wick) and the M1 | `b29b03cf…6286` at every one |
| Negative gate: `beta` → `alpha` in `PreparedLifting`'s middle shear (M1) | 3 tests fail: `prepared_projection_equals_reference`, `attn_prepared_matches_reference_through_wrap_and_reset`, `attn_prepared_projections_follow_a_rebuilt_model`; restored, 0 markers, passes ([negative-gate.log](evidence/negative-gate.log)) |
| `bench-cpu` replay_diffs | 0 in every run |

## Skills used

- `native-space-cycle` (read): a serving-only loop reorder. The same integer operator runs in the same order within each pair, so training and serving stay bit-identical.

### Probe E7: is a scalar trunk faster? No.

I tested the reverse of these two negatives in the same unit: the trunk's noclamp stages given the indexed loop shape that LLVM leaves scalar ([patch](evidence/e7-scalar-trunk-probe.patch.txt)).

- Wick, 5 interleaved pairs: main 1,568 / 1,404 / 1,567 / 1,570 / 1,580 (median 1,568) against the scalar trunk 958 / 989 / 983 / 986 / 989 (median 986). That is **0.63×**, and prefill(512) went from 315 to 508 ms ([e7-speed-ab.log](evidence/e7-speed-ab.log)).
- Asm, trunk v4 over the first 12 KB: main has 36 `vpmuldq` and 48 `imul`; the probe has 6 `vpmuldq` and 73 `imul` ([e7-asm.txt](evidence/e7-asm.txt)).
- 156 tests passed, and the digest `b29b03cf…6286` held at every level.

So the trunk's 64-bit-lane vectorization pays, and claude-501's loss is specific to the attention path. The difference is that attention clamps every shear (`vpminsq`/`vpmaxsq`), while the trunk runs clamp-free under its norm guard.

## Still open

- **Next lead (claude-502):** give `PreparedLifting` the trunk's guard. When `max_abs <= ACT_CLAMP` and `norm2 <= (ACT_CLAMP/2)^2`, no shear clamps and no add wraps, so the reference equals the trunk's clamp-free vector body. Otherwise keep the scalar reference loop. E3 rejected reusing the trunk type because the two differ on the clamped branch. On the guarded branch they are identical.
- `PreparedLifting` still stores `(i64, i64)` per pair. Changing that to `i16` on its own, without the loop change, was not measured separately.

## Plain summary

I rearranged the attention's arithmetic so the processor could work on eight numbers at a time. It did, and the answers stayed exactly the same, but on Wick it ran 4% slower than the original one-at-a-time code. The laptop looked slightly faster, but it was too busy to trust a 3% reading. The change is not merged. I then checked the opposite: the main loop without vectorizing ran at only 63% of the speed. So vectorizing is right, and what made this attempt slow is a safety clamp on every step. The main loop avoids that clamp with an up-front check, and the next unit gives the attention the same check.
