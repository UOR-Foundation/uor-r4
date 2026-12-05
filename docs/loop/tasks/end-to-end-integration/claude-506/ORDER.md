# ORDER: end-to-end-integration, claude-506 (workstream E, unit E11: two-block residency at batch 256 on top of E10, with a learning-rate check)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). Coordinator 2026-12-05T22:38Z: "E11: E9 two-block residency at batch 256 stacked on E10, with an lr check for the larger batch (equal-token loss vs batch 64 baseline 1,186,737 as the comparison; pre-register the bar and the lr grid, red-team it first)". This is not a bar, status or scope change for any milestone.

## Why

- claude-503 (E9) found that `__launch_bounds__(256, 2)` loses 3% at batch 64 and wins 1.38× at batch 256: two blocks per SM need more than 128 blocks.
- claude-504 (E10) made each block 1.82× faster, with registers unchanged at 255.
- Neither unit checked whether batch 256 learns as well per token. Batch 256 takes 4× fewer optimizer steps. At the smoke budget it ended at win_last 1,644,082 against 1,186,737 at batch 64, at the same lr.

## Arms (one RTX 4090; every run on the same pod, run back to back)

| Arm | Code |
|---|---|
| A | main with claude-504 (Givens table), unchanged |
| B | A plus `__launch_bounds__(256, 2)` on `bfy_v4_batch_fwd_bwd_kernel` (claude-503's one-line probe) |

The argv is claude-499's smoke run (evidence/argv.txt there). Only `--batch`, `--lr-q8`, `--pretrain-tokens` and the output paths change. `--lr-q8` defaults to 8,192.

## Runs, in order

1. **Speed and identity:** A and B at batch 256, lr 8,192, 3,276,800 tokens.
2. **lr grid, budget S (3,276,800 tokens, the 1,186,737 baseline):** B at batch 256 with lr_q8 ∈ {16,384, 32,768}. lr 8,192 is run 1.
3. **lr grid, budget L (13,107,200 tokens):**
   - A at batch 64, lr 8,192: the equal-token baseline, 400 steps.
   - B at batch 256 with lr_q8 ∈ {8,192, 16,384, 32,768}: 100 steps each.
4. **Negative control:** B at batch 256, lr 16,384, seed + 1, budget S. It must move win_last and the model sha.

## Pre-registered bars

| Bar | Metric | Pass |
|---|---|---|
| E11-I (identity) | win_last and model sha256, A vs B at batch 256 | equal |
| E11-S (speed) | B@256 tok/s ÷ A@64 tok/s, taken from claude-504's batch-64 arm B mean of 9,284 tok/s | ≥ 1.25× |
| E11-Q (quality per token) | best B@256 win_last on budget L ÷ the A@64 budget-L baseline | ≤ 1.02 |

- Budget S is reported against 1,186,737, as the coordinator asked, but it is not the gate. Batch 256 gets only 25 steps there, and the warmup is a fixed share of those steps.
- If E11-Q fails at every lr in the grid, batch 256 is not adopted and the report says how far the best lr fell short. I will not widen the grid after seeing results, in this unit.
- A failure of E11-I is a stop: no speed number is reported.

## What a pass and a fail unlock

- **Pass:** a follow-up PR sets the default batch to 256 and the chosen lr, and applies the attribute. That PR is not in this unit.
- **Fail on Q:** batch stays 64. The occupancy lever goes back to fewer live registers or more than one block per sequence.

## Compute

- The claude GPU pool pod `vast-64285608` (RTX 4090, $0.893/h) under lease claude/gpu-pool-1205. It is idle now.
- Wick did not answer ssh at 22:40Z.
- About 1.2 h, about $1.10.
