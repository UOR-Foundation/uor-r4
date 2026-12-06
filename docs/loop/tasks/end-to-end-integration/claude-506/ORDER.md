# ORDER: end-to-end-integration, claude-506 (workstream E, unit E11: two-block residency at batch 256 on top of E10, with a learning-rate check)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). Coordinator 2026-12-05T22:38Z: "E11: E9 two-block residency at batch 256 stacked on E10, with an lr check for the larger batch (equal-token loss vs batch 64 baseline 1,186,737 as the comparison; pre-register the bar and the lr grid, red-team it first)". This is not a bar, status or scope change for any milestone.

## Why

- claude-503 (E9) found that `__launch_bounds__(256, 2)` loses 3% at batch 64 and wins 1.38× at batch 256: two blocks per SM need more than 128 blocks.
- claude-504 (E10) made each block 1.82× faster, with registers unchanged at 255.
- Neither unit checked whether batch 256 learns as well per token. Batch 256 takes 4× fewer optimizer steps. At the smoke budget it ended at win_last 1,644,082 against 1,186,737 at batch 64, at the same lr.

## Red-team before compute

A fresh-context reviewer read this ORDER and the trainer before any run. I fixed every finding in this ORDER before compute.

- **Blocker: `win_last` covers different token spans.** The window resets every 100 steps (main.rs:2691–2702). At 400 steps it covers the last 3.28M tokens. At 100 steps it covers the whole run, early loss included.
  - Fix: the quality metric below uses a token-matched window built from `--step-log`.
- **Blocker: the schedule shapes differ.** Warmup is `min(200, total)` steps (main.rs:2284), not a share of the run. Every 25- or 100-step batch-256 run would end at peak lr and never decay, while batch 64 decays.
  - Fix: this unit adds `--warmup-tokens N`, which sets warmup to N / (batch × seq_len) steps. With the flag absent the schedule is unchanged at 200 steps. A unit test pins both shapes.
  - Every budget-L run passes `--warmup-tokens 6553600`. That is 200 steps at batch 64, the stock schedule, and 50 steps at batch 256. Both warm up over the first half of their tokens and then decay to 512.
- **Should-fix: the speed denominator came from another pod.**
  - Fix: E11-S divides by A@64 on the same pod and budget, and B's speed comes from a 100-step run.
- **Should-fix: picking the best of 3 lrs on one seed favours a pass.**
  - Fix: the winner is chosen on seed 1, then re-run on seed 2. Both arms are compared on the mean of two seeds.
- **Nit: overflow.** lr 32,768 is safe: m·lr ≤ 2^43 in i64, and the step is clamped to 4·lr (butterfly_kernels_v4.cu:3302–3337).
- **Nit: check lr per run.** Each run's printed `lr_q8` is checked against the grid value.

## Arms (one RTX 4090; every run on the same pod, back to back)

| Arm | Code |
|---|---|
| A | main with claude-504 (Givens table) plus the `--warmup-tokens` flag |
| B | A plus `__launch_bounds__(256, 2)` on `bfy_v4_batch_fwd_bwd_kernel` (claude-503's one-line probe) |

The argv is claude-499's smoke run (evidence/argv.txt there) with `--step-log`. Only `--batch`, `--lr-q8`, `--pretrain-tokens`, `--warmup-tokens`, `--seed` and the output paths change. `--lr-q8` defaults to 8,192.

## Runs, in order

1. **Identity, budget S (3,276,800 tokens, stock schedule):** A@256 and B@256, lr 8,192.
2. **Budget L (13,107,200 tokens, `--warmup-tokens 6553600`):**
   - A@64, lr 8,192, seed 20261128: the baseline, 400 steps.
   - B@256 with lr_q8 ∈ {8,192, 16,384, 32,768}, seed 20261128: 100 steps each.
3. **Seed 2 (20261129):**
   - A@64, lr 8,192.
   - B@256 at the seed-1 winner's lr.

## Metric

- **Q-window:** the supervised-token-weighted mean of `loss_q15` over the last 3,276,800 training tokens. That is the last 100 step-log lines at batch 64 and the last 25 at batch 256.
- Per-step `loss_q15` is already floored per step, so the mean is exact to within one q15 unit per step.

## Pre-registered bars

| Bar | Metric | Pass |
|---|---|---|
| E11-I (identity) | A@256 vs B@256 at budget S: the whole step log (every step's loss and sup), win_last and the model sha256 | all equal |
| E11-S (speed) | B@256 lr 8,192, budget L, tok/s ÷ A@64 budget-L tok/s on the same pod | ≥ 1.25× |
| E11-Q (quality per token) | mean Q-window of B@256 at the winning lr over two seeds ÷ mean Q-window of A@64 over two seeds | ≤ 1.02 |

- E11-Q also reports the seed delta of A@64. If the B−A gap is smaller than that delta, the report says the two cannot be told apart.
- A failure of E11-I is a stop: no speed number is reported.
- If E11-Q fails at every lr in the grid, batch 256 is not adopted. I will not widen the grid in this unit.
- Budget S win_last is reported against 1,186,737, as the coordinator asked, but it is not a gate.

## What a pass and a fail unlock

- **Pass:** a follow-up PR sets the training default to batch 256, the chosen lr and token-based warmup, and applies the attribute.
- **Fail on Q:** batch stays 64. The occupancy lever goes back to fewer live registers or more than one block per sequence.

## Compute

- The claude GPU pool pod `vast-64285608` (RTX 4090, $0.893/h) under lease claude/gpu-pool-1205. It is idle.
- About 1.8 h, about $1.60.
- The pinned inputs (the proto2 corpus, heldout.u16 and the tokenizer) live only on Wick. Wick's ssh stalled at authentication at 22:40Z and 22:55Z. The runs start when the inputs reach the pod.
