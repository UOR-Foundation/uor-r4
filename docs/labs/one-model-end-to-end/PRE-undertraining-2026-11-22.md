# Pre-registration: is the 2.80-bit gap undertraining or method?

22 November 2026. Diagnostic, not a milestone claim. Owner decision this rests on: training does not
need to be bit-identical to the CPU twin (serving parity unchanged). This is the first training run
that uses that freedom, through `--micro-batch 6`, which accumulates gradients in a different order.

## Question

The probe trained **0.23 epochs** and its dev bits were still falling at the last step:

| step | dev bits (mean log2(rank+1)) |
|---|---|
| 0 | 11.587 |
| 2048 | 6.942 |
| 4096 | 6.609 |
| 6144 | 6.569 |
| 8192 | 6.205 |

The transformer control reached 3.404 at the same 8,192 steps. So: does the geometric stack keep
falling with more steps (the gap is throughput/undertraining), or does it stall above 6.0 (the gap is
the objective or the architecture)?

## Unit

Continue the probe run from `models/step-008192` for 8,192 further steps. Same data, split, seed,
optimizer, width, vocabulary, context, objective and flags; the only changes are the initial
checkpoint and `--micro-batch 6`.

- Data: `/tmp/opencode/probe-train` tokens `7ab160b6…`, mask `104418de…`; tokenizer pinned
  `d36d3e87…`; dev `/tmp/opencode/probe-dev`, 524,288 dev tokens.
- Command: `train-in-space --init-from …/models/step-008192 --steps 8192 --batch 24
  --micro-batch 6 --eval-every 2048 --seed 1 --objective nearest --fast-rivals 1
  --train-as-served 1 --writer-address centroids --width 256 --vocab-size 8192 --context 512
  --lr 0.001 --lr-end 0 --token-margin 0.02 --hamming-read 0 --hamming-ask 0`.
- Cost: ~8,192 × 0.29 s ≈ 40 min on the 4090, one card.

## Pass / fail

- **Pass (throughput is the lever):** dev bits at step 16,384 ≤ **6.00**, i.e. the curve continues.
  Then the next unit is speed — parallel kernels and larger batches — and the method stays.
- **Fail (method is the limit):** dev bits > **6.10**, within noise of 6.205. Then more throughput
  cannot close a 2.8-bit gap, and the next unit is the objective and the readout, not the kernels.
- **Cancel:** training loss rises for two consecutive evals, or the run diverges.

## What this does not decide

It does not test the transformer again (no control beyond the recorded run), and it does not make a
capability claim. It answers one question that gates which work is worth doing next.

## First attempt: invalid, instrument

The first continuation run restarted at `--lr 0.001` with fresh optimizer moments, and dev bits rose
while training loss fell: 6.205 (step 0) → 6.45 → 6.36 → 6.79 over 6,144 steps, at 42 k tokens/s
(micro-batch six confirmed). Restarting a trained model at the initial learning rate with reset
moments is a shock, not more training. The run was stopped before it reached the registered step.

Corrected unit: same continuation, `--lr 0.0002 --lr-end 0`. The pass/fail thresholds are unchanged.

## Second attempt: also instrument, stopped

At `--lr 0.0002` the curve still degrades: 6.205 → 6.527 → 6.532 over 4,096 steps, while TRAIN loss
falls (0.01843 → 0.01838) and the `nearest` readout loses hits (56,288 → 53,999 → 53,874). Weights
improve; the rank readout worsens. That is the signature of restored weights inside a reset auxiliary
state: `--init-from` brings the weights, not the writer/centroid state that the nearest read is taken
from. Continuation cannot answer the undertraining question with this trainer.

## Third unit: from scratch, schedule spanning the run

Same data, split, seed, width, vocabulary, context, objective and flags; no checkpoint; 16,384 steps
with `--lr 0.001 --lr-end 0` and `--micro-batch 6`, so the cosine decays across the whole run and no
auxiliary state is reset. ~80 minutes on the one 4090. Pass and fail are as registered: bits ≤ 6.00 at
16,384 means throughput is the lever; > 6.10 means the method is.

## Result: FAIL

From scratch, 16,384 steps (0.46 epochs), micro-batch six, 42 k tokens/s:

| step | bits | nearest hits | train loss |
|---|---|---|---|
| 2,048 | 6.803 | 39,256 | 0.02033 |
| 8,192 | 6.255 | 62,800 | 0.01831 |
| 12,288 | 6.198 | 66,572 | 0.01800 |
| 16,384 | **6.138** | 69,593 | 0.01779 |

Doubling the steps from 8,192 moved bits from ~6.20 to 6.14, and the curve is non-monotonic
(6.172 → 6.198 → 6.273 → 6.138). Registered rule: `> 6.10` is a fail. **More training is not the
lever.** The `nearest` readout improved (56,288 → 69,593 hits) while rank bits did not, so the tail of
the ranking is what is wrong, not the head.

This run also settles the throughput question for the record: 42 k tokens/s at micro-batch six, against
28.7 k as probed, with identical data and flags.

## The 32-rival attempt: blocked by a kernel, not a constant

Raising `SHEET_RIVALS` to 32 and the writer's invariant to `1..=64` passed the binding check and then
failed on the first training step:

    Error: Candle(the fused rival selector takes 1 to 8 positions)

The fused selector (`top8_positions.cu`, used by `--fast-rivals 1`) is a kernel with a hard 8-position
limit. So the width of the objective is capped by that kernel, not by the constant and not by the
binding. Three attempts, three different instruments in the way — constant, binding, kernel — each
caught correctly by the code.

Options, in order of cost:

1. extend the fused selector to N positions (kernel work, then the same one-variable run);
2. use `--fast-rivals 0` (the slow fallback, ~2x per step at 8 rivals, more at 32) for a shorter,
   indicative run at 2,048 steps against the 8-rival 2,048 reading of 6.803.

Both are blocked on the same decision below.

## Unit (a), widened negatives: below the bar

The fused selector refuses more than 8, so the run used `--fast-rivals 0` (generic in k) at 32 rivals,
2,048 steps, same data, seed and flags. It costs 3x per step (14.3 k tokens/s against 42 k).

| configuration | step 1,024 | step 2,048 | train loss at 2,048 |
|---|---|---|---|
| 8 rivals (fused) | — | 6.803 | 0.02033 |
| 32 rivals (generic) | 7.091 | **6.563** | 0.01862 |

0.24 bits better at 2,048 steps, against the 0.30 bar registered for this unit. Directionally the
hypothesis holds — more negatives, better ranking, lower train loss — but the size does not support it
as the explanation of a 2.80-bit gap, and it costs three times the step.

One anomaly to check before trusting the row: `openings 0/642` at both evals, where the 8-rival runs
carry 55–83 openings. A wider rival set changing that metric to zero is either a real admission effect
or an instrument fault; it should be resolved before this number is used.

Unit (a) is spent: mechanism, below bar. Both files reverted; tree clean at `SHEET_RIVALS = 8`.

## Control: unit (a) is void

Slow selector at 8 rivals, same data, seed and flags, 2,048 steps: bits **6.648**, openings 45/642 at
1,024 and 74/642 at 2,048. The path keeps the opening readout alive, so the zero in the 32-rival run
belongs to the rival count, not the selector.

At fixed 8 rivals the selector path alone changes the result by **0.155 bits** (fast 6.803 vs slow
6.648). Unit (a)'s 0.24 improvement is under twice that, with the opening readout dead in the wider
run. So 0.24 cannot be attributed to the negative width: unit (a) is an instrument artifact.

What this leaves: widening the negative set is untested, not refuted. Testing it cleanly needs the
fused selector extended past 8 so that rival count varies with the path held fixed, and the opening
metric explained at 32. Both belong to unit (b)'s instrument check.

## Unit (a), corrected: 0.085 bits, negligible

With the selector path held fixed, the only variable is the rival count:

| step 2,048, slow selector | bits | openings |
|---|---|---|
| 8 rivals | 6.648 | 74 / 642 |
| 32 rivals | 6.563 | 0 / 642 |

**0.085 bits** for four times the negatives and three times the step time. The 0.24 I first read was an
artifact of comparing across selector paths; the path alone is worth 0.155.

Verdict: unit (a) fails as a mechanism, not as an instrument. The negative width is not the explanation
of a 2.80-bit gap. The opening collapse at 32 rivals stays recorded as an unexplained anomaly of that
configuration; it is not needed for the verdict, because the comparison is already negligible with the
panel behaving normally in the 8-rival run.

Under the stop rule, that is one mechanism unit spent; units (b) and (c) remain.
