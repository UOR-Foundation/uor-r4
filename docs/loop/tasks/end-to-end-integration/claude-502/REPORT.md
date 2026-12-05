# REPORT: end-to-end-integration, claude-502 (workstream E, unit E8: the trunk's norm guard for the attention projections' lifting butterflies): **KEEP, BAR MISSED AND STATED.** Wick serve decode went from 1,596 to 1,632 tok/s median (1.02×), faster in all 5 interleaved pairs. The self-set bar was ≥ 1.05×. The output is bit-identical: digest `b29b03cf…6286` at every level on Wick and on the M1, and both negative gates fail as they must.

## What did not work, first

- **The Wick bar of ≥ 1.05× was not met (1.02×).**
  - Main ran 1,596 / 1,630 / 1,592 / 1,598 / 1,571 and E8 ran 1,627 / 1,660 / 1,625 / 1,656 / 1,632. Every pair is a win, by +1.9% to +3.9%.
  - Prefill(512) medians went from 307 to 298 ms. Load was 3.3 and Tctl 67–68 °C ([speed-ab.log](evidence/speed-ab.log)).
  - [claude] decision review: I keep and merge this. The gain is small but consistent. The change is exact for every input: proof plus two negative gates. It also reverses the cost claude-501 found. A threshold miss of this size is a keep-and-iterate, not a reject. Casey can reverse this.
- **The M1 was not quiet** (load average 17–20: Spotlight indexing and other apps), so its decode numbers are unresolved.
  - 5 interleaved pairs: main 1,243 / 901 / 1,158 / 1,115 / 1,193 (median 1,158) against E8 986 / 1,233 / 1,296 / 1,221 / 1,316 (median 1,233).
  - Prefill, which is steadier, was faster in all 5 pairs: median 432 → 371 ms ([m1-ab-digest.log](evidence/m1-ab-digest.log)). There is no sign of a regression on the serving device.
- **Smaller gain than the profile suggested.** Attention is 24.4% of cycles, and the clamp-free loop removes only part of it. After E8 the v4 attention code still has 33 `vpminsq`/`vpmaxsq` (from 47) and 8 `cmovl` (from 17) ([asm.txt](evidence/asm.txt)). These come from the clamped tails elsewhere in the step (Q12 diagonal, QK-Norm, residual add), which this unit did not touch.

## What changed

`PreparedLifting::forward_inplace` (`butterfly_rotor.rs`) computes `max_abs` and `norm2` of its input. When `stages <= 12`, `len <= 65536`, `max_abs <= ACT_CLAMP` and `norm2 <= (ACT_CLAMP/2)^2`, it runs `forward_noclamp`: the trunk's loop shape (`chunks_exact_mut` + `split_at_mut` over `i16` alpha/beta arrays), with no clamp. Otherwise it runs `forward_reference`, the previous loop unchanged.

Why the guarded branch is exact: the stage-wise Givens norm bound already relied on by the trunk keeps every intermediate below 2,969,500 < `ACT_CLAMP`. So `round_shift_q15`'s clamp never fires and no `i32` add wraps.

## Measurements

Wick (Ryzen 9 9950X), core 12, `bench-cpu --context 512 --gen 128 --runs 5`, snapshot `stage4.uorbfy04`. Main is `8e52586e`. Both builds are default release builds at auto level (v4), and the pairs are interleaved in one session.

| Pair | main decode tok/s | E8 decode tok/s | main prefill(512) | E8 prefill(512) |
|---|---|---|---|---|
| 1 | 1,596 | 1,627 | 303 ms | 302 ms |
| 2 | 1,630 | 1,660 | 301 ms | 298 ms |
| 3 | 1,592 | 1,625 | 307 ms | 301 ms |
| 4 | 1,598 | 1,656 | 308 ms | 297 ms |
| 5 | 1,571 | 1,632 | 309 ms | 298 ms |
| **median** | **1,596** | **1,632** (1.02×; bar 1.05×) | 307 ms | 298 ms |

M1 (loaded, unresolved): decode median 1,158 → 1,233, and prefill median 432 → 371 ms. Raw logs are in [evidence/](evidence/).

## Checks run at the head

| Check | Result |
|---|---|
| Full `uor-r4-native-vector --features butterfly-research` with `UOR_R4_STAGE4` (Wick) | 156 passed, 0 failed; stage4 40,000 probes and 600 tokens `step == step_greedy` |
| Full suite on the M1 | 155 passed |
| `replay-digest` at forced baseline / v3 / v4 / auto (Wick), and on the M1 | `b29b03cfc285ad2faf2ad61b09e3fadde3498c77ceb92849ca152e76188de286` everywhere |
| Negative gate (a): `+2^14` dropped in the clamp-free middle shear | 3 tests fail (the probe, wrap-and-reset, staleness); reverted ([log](evidence/negative-gate-noclamp.log)) |
| Negative gate (b): guard loosened (`norm2` bound ×16, no `max_abs` bound) | `prepared_projection_equals_reference` fails; reverted, 155 pass ([log](evidence/negative-gate-guard.log)) |
| `bench-cpu` replay_diffs | 0 in every run |
| `unsafe` | none added; `#![forbid(unsafe_code)]` unchanged |

## Skills used

- `native-space-cycle` (read): a serving-only branch whose arithmetic equals the reference operator wherever it runs. The training path is untouched, and training and serving stay bit-identical.

## Still open

- The remaining clamped code in the attention step: the Q12 diagonal, QK-Norm and residual add. Each could take the same guard reasoning.
- The trunk is still 45.6% of cycles. claude-500 (narrower lanes) and claude-501's probe (scalar) both lost to the current vector form, so the next trunk idea has to cut work, not change lane width.
- The M1 speed needs a quiet-machine rerun, with build directories excluded from Spotlight.

## Plain summary

The attention's arithmetic checked for overflow on every single step. I added one check up front that proves overflow cannot happen for the whole vector. When that holds, the fast loop runs without the per-step checks. The answers are bit for bit the same. Wick got about 2% faster, in every one of five side-by-side runs. That is less than the 5% I had aimed for, so I am keeping it and saying so.
