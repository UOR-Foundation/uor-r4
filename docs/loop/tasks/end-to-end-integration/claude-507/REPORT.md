# REPORT: end-to-end-integration, claude-507 (workstream E, unit E12: exact fast integer divide and the RMSNorm sites): **EXACT, BUT NO MEASURABLE SPEED GAIN. NOT MERGED.** `div_u64_fast` gives floor(n/d) bit for bit: 0 mismatches in 9.7e9 checked cases, and training is identical in loss, model sha and every step's loss. On the clean pairs it is only 1.009× faster, below the pre-registered 3% floor. The code is kept as a patch in evidence and is not shipped.

## What did not work, first

- **No speed gain.** In the clean pairs 2 and 3, B ÷ A tok/s was 9,269 / 9,195 = 1.008× and 9,265 / 9,182 = 1.009×. After claude-504 removed the Givens divides, the remaining divides (quaternion normalisers, the stereographic gate, PKM weights, the kv floor-divides, RMSNorm) are not a measurable share of the fused kernel's time.
- **The RMSNorm sites were too small to matter on their own.** I estimated this in the ORDER before compute and widened the unit to every divide site, which did not help either.
- **Pair 1 is contaminated, and I excluded it from the speed ratio.**
  - Another process used 8 GB of the pool card through p1A, p1B and the start of p2A: pids 19274 and then 24252, listed in [runs/p1A/gpu.txt](evidence/runs/p1A/gpu.txt) and [runs/p1B/gpu.txt](evidence/runs/p1B/gpu.txt).
  - Pair 1 ran 493 s vs 534 s, against 342–346 s in the clean pairs.
  - Its identity results still count: loss, sha and step log are equal.
- **ptxas:** the fused kernel's stack frame grows from 1,312 to 1,424 B. Spills are 1,496 / 1,724 B, against 1,496 / 1,676 on main. That is a small extra cost that partly offsets the shorter divide path.

## What changed

- **No code merges.**
  - The full change is in [div_u64_fast.patch](evidence/div_u64_fast.patch), 594 lines. It has `div_u64_fast`, the RMSNorm isqrt and sum narrowing, the `bfy_v4_div_fast_check_kernel` gate kernel and the `div-fast-check` subcommand.
  - The PR commits it, then reverts it, so main keeps the shift-subtract divide.
- This unit adds its ORDER, REPORT and evidence, plus one notebook row.

## Checks run at the head (pre-registered gates)

| Gate | Result |
|---|---|
| G1: every (n, d) with n, d < 2^12 | 16,777,216 cases, **0 mismatches** |
| G2: 2^40 / r for every r in [1, 2^32) | 4,294,967,295 cases, **0** |
| G2: stereographic gate pairs, z in [1, 2^18] | 262,144 z values (both divides), **0** |
| G3: random widths with power-of-two and ±1 edges | 4,294,967,296 cases, **0** |
| isqrt_u64 vs isqrt_u128 on random u64 | 1,073,741,824 cases, **0** |
| G4: training identity, 3 A/B pairs (A = main + claude-504, B = this unit, batch 64) | loss 1,186,737, model sha `79917e2c…`, steps.log sha `61fcd44a…` all equal in all 6 runs; givens_table_stale=0 |
| G5 negative: correction loops removed | **35,081,784 mismatches** (G1 34,053; G2 293,258 + 1,834; G3 34,752,639), so the gates can fail |
| G6: `ptx-scan` on the B cubin | pass: no div, rem or rcp |

Sources: [build.status](evidence/build.status), [G123B.log](evidence/G123B.log), [G5N.log](evidence/G5N.log), [run.status](evidence/run.status), [ptxscanB.json](evidence/ptxscanB.json).

The negative arm shows the estimate alone is already right in more than 99% of random cases. Only the correction loops make it exact, and only the gates can show that.

## Measurements

The pod was `vast-64285608` (RTX 4090, nvcc 12.8), under the claude GPU pool lease. The argv is claude-499's smoke run at batch 64 with `--step-log`.

| Pair | A s / tok/s | B s / tok/s | B ÷ A |
|---|---|---|---|
| p1 (co-tenant, excluded) | 493 / 6,443 | 534 / 5,947 | 0.92 |
| p2 | 345 / 9,195 | 342 / 9,269 | 1.008 |
| p3 | 346 / 9,182 | 343 / 9,265 | 1.009 |

## CRT question, closed

Casey asked (21:04Z) whether the Chinese remainder theorem plus Z/256Z popcount arithmetic could cut the butterfly divides.

- claude-504 removed the divides that mattered by turning them into a table. This unit shows the rest no longer matter.
- No remaining divide is worth an RNS or CRT treatment.
- Rescale-and-round follows nearly every product and needs a conversion back from residues, so the answer stays no for this kernel.

## Compute

- `vast-64285608` under the claude pool lease, 22:57–23:48Z.
- About 0.9 h at $0.893/h, plus about 0.2 h for building and copying inputs: about $1.

## Skills used

- `native-space-cycle` (read): the integer operator's results are unchanged, which the step logs prove.

## Still open

- The lever is the fused kernel's register pressure and occupancy (claude-503, claude-506), not arithmetic.
- `div_u64_fast` could be re-measured if a future kernel is divide-bound again. The patch and gates are ready for that.

## Plain summary

The GPU has no divide instruction, so our code divides one bit at a time. I wrote a faster divide that guesses the answer with a few multiplications and then corrects the guess. It gives the exact same answer every time: I checked nearly ten billion cases, and training produced the identical model. But training ran less than 1% faster, because after the last fix almost no time is spent dividing. I'm not merging it, since extra code that buys no speed is not worth keeping in the kernel.
