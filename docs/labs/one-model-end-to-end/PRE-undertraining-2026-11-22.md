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
