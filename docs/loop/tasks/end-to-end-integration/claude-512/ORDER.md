# ORDER: end-to-end-integration, claude-512 (workstream E, unit E13: does batch 256 learn as well as batch 64 on a long run, judged on held-out text?)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md).

Coordinator, 2026-12-06T00:28Z:

> E13, the validation E11 still lacks, pre-registered and red-teamed first: batch 256 vs batch 64 at equal tokens on a longer run (at least 100M tokens …), 2 seeds each, lr grid widened above 32768 … on a short pre-pass, scored on a HELD-OUT loss (not the train window), bar fixed before running.

This is not a bar, status or scope change for any milestone.

## Why

- claude-506 (E11) showed that batch 256 with `__launch_bounds__(256, 2)` trains at 3.19× the tok/s of batch 64. It is bit-identical to the same code without the attribute.
- Its quality evidence is weak:
  - The runs saw 13.1M tokens.
  - The pre-registered measure was a train-loss window, and the gap was inside seed noise.
  - The best lr, 32,768, was at the edge of the grid.
- Its held-out reading, which was not pre-registered, had batch 256 1.4% lower on chat-v0-p2.
- Batch 256 becomes the training default only if this holds on a run 8× longer, scored on held-out text, with both arms' lr tuned the same way.

## Arms

| Arm | Code | Batch |
|---|---|---|
| A | PR 4559 head `c0a4a79ce17d5b10dd958b0b3ab1484c4aa680d8` (E10 Givens table + `--warmup-tokens`) | 64 |
| B | A plus `__launch_bounds__(256, 2)` on `bfy_v4_batch_fwd_bwd_kernel`, applied by sed at build as in claude-506 | 256 |

- The argv is claude-506's, which is claude-499's smoke argv: d512, l10, ReGLU 4, PKM 8×32, attention layers 2,4,6,8, the kv-ptr-adv exit head, `--smoke` and `--step-log`.
- Only `--batch`, `--lr-q8`, `--pretrain-tokens`, `--pretrain-stages`, `--warmup-tokens`, `--seed` and the output paths change.
- Each host records nvcc's version and both binaries' sha256 (`build.status`).

## Phase P: lr pre-pass, the same shape as Phase M at 1/8 scale

- **Budget and schedule:**
  - 13,107,200 tokens, `--pretrain-stages 4`.
  - `--warmup-tokens 819200`, which is 6.25% of the run, the same share as in Phase M.
  - Seed 20261128.
- **claude-506's runs do not count as grid points.** Their warmup was 50% of the run and they had 1 stage, so their schedule shape differs.
- **Grids** (each arm brackets its expected best from both sides):

| Arm | lr_q8 |
|---|---|
| A@64 | 8,192, 16,384, 32,768 |
| B@256 | 16,384, 32,768, 65,536, 131,072 |

- **Selection metric:** E1 dev-tune `all_answer` micro-BPB at the final stage. That is the dev split, a different file from the chat-v0-p2 `heldout.u16` that scores the bars.
  - Each arm takes its lowest value. Ties go to the lower lr.
- **Edge rule, applied at both ends:** if an arm's best is at the highest or lowest lr in its grid, I run one more doubling or halving for that arm, once.
  - If that run wins, it is used, and the report says the optimum may lie further out.
- **A loss for that lr, not a stop:**
  - the trainer errors;
  - the loss rises past its step-1 value;
  - the final-stage chat-v0-p2 is worse than stage 1's.
  - Weights saturate silently at ±32,767, so a too-high lr can stall rather than diverge. A stalled run shows up through the stage comparison.

## Phase M: main runs

- **Budget:** 104,857,600 tokens. Nominally that is 3,200 steps at batch 64 and 800 at batch 256.
  - The trainer packs dialogues into `batch` lanes and drops lane tails per stage (`build_carry_streams`), so the tokens actually consumed differ by arm.
  - Each run's consumed tokens = step-log lines × batch × 512. The report gives this for every run.
- **Schedule:** `--warmup-tokens 6553600`. That is 200 steps at batch 64 and 50 at batch 256, then a linear decay to 512 over the whole pretrain phase.
- **Stages:** `--pretrain-stages 4`. Held-out evals run after each quarter of the run.
  - The schedule spans the whole phase (main.rs:2658).
  - Each stage's eval reads the current model (main.rs:2729). `best_model` only selects which model is checkpointed.
- **Seeds:** 20261128 and 20261129 for each arm, at its Phase P lr. That is 4 runs.
  - If A's two final H values differ by more than 1.5%, I run a third A seed (20261130). A's mean is then over 3 seeds.

## Metric

- **H (primary):** the final-stage chat-v0-p2 `stream_basis_micro_bpb`.
  - This is the trainer's held-out eval: 512 windows of 384 tokens from the pinned `heldout.u16`.
  - It is checked against a CPU spot-check inside the trainer.
  - The trainer's `se_micro_bpb` is the sampling error of those fixed windows, which both arms share. It is not a confidence interval on B−A, and the report does not use it as one.
- **Secondary, reported but not gates:**
  - E1 `all_answer` and `novel_absent_answer` micro-BPB;
  - chat-v0-p2 top-1 ‰;
  - claude-506's train Q-window;
  - each stage's H, which gives the learning curve per arm;
  - tokens consumed;
  - tok/s.

## Pre-registered bars, fixed before any Phase M run

| Bar | Pass |
|---|---|
| E13-H: not worse on held-out | mean(H of B) ÷ mean(H of A) ≤ 1.010 |
| E13-W: no bad seed | max(H of B) ≤ max(H of A) × 1.015 |
| E13-R: runs are valid | Every run completes all 4 stages. Any trainer error fails this bar; that includes the Givens-table check (main.rs:2761) and the CPU spot-check. B's consumed tokens are ≤ A's × 1.005, so B is never given more data. |

- If |gap of means| is smaller than the larger of the two arms' seed deltas, the report says the arms cannot be told apart, whichever way the gap falls.
- The bars are one-sided ("not worse"). The aim is to adopt the faster arm, not to show that it is better.

## What a pass and a fail unlock

- **Pass on all three bars:** a follow-up PR makes batch 256 the training default, with B's Phase P lr, token-based warmup and the attribute.
- **Fail on E13-H or E13-W:** batch stays 64. The per-stage H shows whether B was catching up or falling behind. The occupancy lever goes back to fewer live registers, or to more than one block per sequence.

## Compute

- No two runs need to share a machine. Every run is a separate process with its own seed and lr.
  - The trainer is integer-only and was replay-equal on 3 machines in claude-488. So a run's numbers should not depend on which RTX 4090 it ran on.
  - This is checked once: pre-pass run B lr 32,768 runs on both Wick and the pod, and the two must give identical step logs.
- tok/s is compared only within a machine. Speed is not a bar here; E11 settled it.
- **Placement:**
  - **Wick's RTX 4090** (free at 00:30Z; Shannon has priority): the B pre-pass, then B seeds 1 and 2, about 1.1 h each.
  - **`vast-64320168`**, 2 × RTX 4090 at $1.044/h, under lease claude/claude-510 (this unit's first number; renumbered to claude-512 because claude-510 was taken in m2-train-grounded-replies) for 6 h: the A pre-pass on both cards, then A seeds 1 and 2, one per card, about 3.5 h.
  - The shared claude pool pod `vast-64285608` is busy with another session's job, so it is not used.
- Estimated spend: about $6. The runs are detached, with a status file per card and a watcher. The pod is downed once the results are off it.

## Red-team before compute

A fresh-context reviewer read the first draft of this ORDER and the trainer before any run. There were no blockers; I fixed every finding above.

- Overflow at the top lr is clear: m·lr ≤ 2^46 in i64, and lr_q8 is i32 everywhere.
- The no-difference rule now uses the larger of the two arms' seed deltas. In claude-506, A's held-out seed delta was only 597 µBPB, against B's 27,057.
- E13-W is tightened to 1.015. A third A seed is added if A's two seeds disagree.
- B's consumed tokens are now checked, so it cannot gain from the packing.
- Phase P now has Phase M's shape (6.25% warmup, 4 stages), instead of reusing claude-506's 50%-warmup runs.
- Both arms' grids now bracket their expected best, with the edge rule at both ends.
- A stall now counts as a loss: final H worse than stage 1's.
-- 

## Amendment, coordinator 2026-12-06T03:04:55Z (before the Phase M runs)

> After A@65536: if tuned B@256 is still more than 5% worse than tuned A@64 on dev-tune, end the batch-256 line as a pre-registered KILL. Record E11 as superseded: its pass compared against an untuned baseline. Do not spend the long run, and release the pod at once. Keep the two-block kernel change only if it is bit-identical and harmless at batch 64; otherwise leave it out of main.

- Phase P stays as written. Phase M runs only if B's best E1 is within 5% of A's best E1.
- The edge rule is applied to arm A (best at its top lr, so one more doubling). It is not applied again after that, because the kill decision does not depend on it: A's best can only fall.
- This unit was first drafted as claude-508 (a clash with PR 4565), then ran as claude-510 (the pod lease name), and is claude-512 because claude-510 and claude-511 are taken in m2-train-grounded-replies.
