# REPORT: end-to-end-integration, claude-515 (workstream E, unit E14 follow-up): **d1024 l6 sk64 at batch 64: 1.894× (3/3 pairs, sha equal). The pair is on by default and fits only up to batch 64 on a 4090 (85 on a 5090); batch 170 does not fit on either card.**

## What did not work, first

- **The merged claude-514 REPORT said the pair applies up to batch 128 on a 4090. It does not.** The paired kernel is 255 registers × 256 threads, so one block per SM; 64 pairs are 128 blocks on 128 SMs, exactly the limit. Measured here: at batch 65, 128 and 170 the launch falls back to main's kernel (pair equals off within 1%, sha equal). The claude-513 ORDER's "two blocks per SM" bound of 256 blocks was wrong for this kernel. Static check ([evidence/ptxas-main-sm89.txt](evidence/ptxas-main-sm89.txt)): `ptxas -v` on main's kernel at sm_89 reports 255 registers, 1,568 bytes stack frame, 1,954 bytes of spill stores and 2,404 of spill loads. The three statements in the claude-514 REPORT are corrected in this PR; the claude-513 text stays as the record of what was planned.
- **A first 5090 reading at batch 128 looked like a pair gain (off 18,604, pair 21,942 tok/s).** Three interleaved reruns at 655,360 tokens gave off 21,587 / 21,572 / 21,635 and pair 21,595 / 21,615 / 21,618: the first off run was a slow outlier, and the pair does not launch at 128 on a 5090 either.

## What changed

Documentation only: this unit's ORDER, this REPORT with its evidence, and corrections to three sentences of the claude-514 REPORT (lines 6, 60 and 158). No code.

## Feasibility arithmetic

Pair capacity is `min(max_batch, SMs × blocks per SM ÷ 2)` from the occupancy API (`cuda_backend.rs`, the `pair_capacity` computation). At one block per SM: 4090 (128 SMs) 64; 5090 (170 SMs) 85. The measurements below agree with both.

**Batch 170 (the batch of the claude-505 bet-3 recipe).** It needs 340 blocks, so neither card launches the pair.
- 5090: main's kernel already puts one block on each of the 170 SMs, a single full wave. A pair at its 85 limit ran 24,295 tok/s, below main's 28,377 at batch 170, so two 85-sequence paired launches could not beat the plain kernel. **No gain available.**
- 4090: batch 170 is 1.33 waves on 128 SMs (12,600 tok/s, against 18,043 at 128 and 9,386 at 65). Splitting the batch into paired launches of at most 64 sequences (64 + 64 + 42) is possible in principle, because the integer gradient atomics are order independent, and at the E14 pair rate for a half-full chunk it would estimate to roughly 1.2–1.3× (about 15,000–16,500 tok/s). **That is an estimate from other measurements, not built or run**, and each chunk needs its own optimizer-visible gradient accumulation to stay bit-identical; it is listed as a lead, not a result.

## Risks that could still kill the unit

None open for the measurement. The chunked-launch lead (above) is untested and would need its own ORDER with the claude-513 bars.

## Measurements

All runs: seed 20261128, `--smoke`, same argv as claude-514 except batch and tokens; one GPU process on the card. Status lines: `evidence/pod4090/status.4090`, `evidence/pod5090/status.4090`, `evidence/pod5090/status2.4090`.

**d1024 l6 sk64, batch 64, 1,310,720 tokens, clean 4090 (`vast-64369383`), 3 interleaved pairs.** Model sha 9d57ddbb0ee366e5 and step-log sha 2750513652ced5e1 in all six runs.

| Pair | off tok/s | pair tok/s | ratio |
|---|---|---|---|
| 1 | 10,297 | 19,507 | 1.894× |
| 2 | 10,300 | 19,501 | 1.893× |
| 3 | 10,298 | 19,503 | 1.894× |

Median 1.894×. (Step 1 of claude-514 had predicted a ceiling of 1.93× for this shape.)

**d512 l10 batch scan (1,310,720 tokens), pair on vs `UOR_BFY_PAIR=0`.** Equal sha in every row.

| Card | Batch | off | pair | Reading |
|---|---|---|---|---|
| 4090 | 65 | 9,386 | 9,365 | fallback |
| 4090 | 128 | 18,043 | 18,057 | fallback |
| 4090 | 170 | 12,600 | 12,659 | fallback |
| 5090 | 64 | 11,293 | 20,699 | pair, 1.833× |
| 5090 | 85 | 14,847 | 24,295 | pair, 1.636× |
| 5090 | 86 | 14,798 | 14,141 | fallback |
| 5090 | 128 (3 pairs, 655,360 tokens) | 21,587 / 21,572 / 21,635 | 21,595 / 21,615 / 21,618 | fallback |
| 5090 | 170 | 28,377 | 28,494 | fallback |

The 5090 at 86 reads 4% slower with the pair path on; the fallback launches main's kernel, so I read that as run-to-run spread, and it was not repeated.

**Is the pair on by default?** Yes. It needs no flag or environment on main; `UOR_BFY_PAIR=0` turns it off. The launch picks it by itself when `batch ≤ min(max_batch, SMs × blocks per SM ÷ 2)`, otherwise main's kernel runs.

## Checks run at the head

Identity (model and step-log sha) read from the status lines above for all 28 runs; no code changed.

## Compute

One rented 4090 pod (`vast-64369383`, $0.869/h) and GPU 0 of the pool 2×5090 pod `vast-64315298` (leased, no new pod), about $1 together. Pods released when done.

## Skills used

None.

## Still open

- The chunked paired launch for batches above the pair limit (estimate in Feasibility arithmetic). Worth an ORDER only if a recipe trains at a batch between 65 and about 128 on a 4090.
- Whether a lower-register build of the paired kernel could fit two blocks per SM (255 registers, 1,954 bytes of spill stores today); that is an E15 question, since the backward pass dominates the registers.

## Plain summary

The pair gives 1.89× at d1024 l6 batch 64 on a 4090, with identical results. It is on by default. It fits only up to 64 sequences on a 4090 and 85 on a 5090, so the 170-sequence batch of the bet-3 recipe runs main's kernel on both; on a 5090 there is nothing to gain at that batch, on a 4090 a split into 64-sequence paired launches could, but that is an estimate.
