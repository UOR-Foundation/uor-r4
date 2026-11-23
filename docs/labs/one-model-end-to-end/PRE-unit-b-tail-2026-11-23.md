# Pre-registration: unit (b), the tail of the ranking

23 November 2026. Second of the three units the stop rule allows. Not started until its instrument
check passes.

## What the evidence says

At 6.14 bits the head ranks well and the tail does not: `nearest` hits rose 56,288 → 69,593 over
16,384 steps while mean `log2(rank+1)` stayed at 6.14, so the target usually lands well outside the
top few. The objective trains the target to beat `SHEET_RIVALS` neighbours (8), and widening that to 32
bought 0.24 bits at three times the cost — real, but not the explanation.

So the hypothesis for unit (b): **the loss constrains only the top-k comparison, and the metric is the
mean rank over the whole candidate set.** A loss over the admitted set, not a margin against k of it,
is the smallest change that targets the measured quantity.

## The change, smallest first

1. Keep the writer and the candidate inventory exactly as they are.
2. Replace the k-times max-mask hinge with a **listwise rank loss over every admitted candidate** for
   each row: the target must outrank all of them, weighted by 1/rank, so the tail carries gradient.
   The candidate count is already `kept_cells × slots`; no new kernel is needed if the loss can be
   expressed over the existing `(rows, count)` score tensor.
3. Nothing else changes: same data, seed, optimizer, width, vocabulary, context, micro-batch six.

## Instrument check, before any run

The failure mode of unit (b) is an instrument one: a loss that reports a falling number while the tail
it claims to train has no gradient. Before the run, check on 16 steps:

- the candidate count per row actually used by the loss equals `kept_cells × slots`;
- the gradient on a candidate at maximum rank is non-zero (perturb one row's lowest-scored candidate
  and see the loss move);
- `dev_nearest.rank_bits` and the loss move in the same direction on a short run, or the discrepancy
  is explained;
- `openings` is non-zero, or the unit (a) anomaly is resolved as an admission effect rather than a
  metric fault.

If any check fails, the unit does not run and the instrument is the finding.

## Pass / fail

Baseline: 8 rivals, micro-batch six, from scratch, 8,192 steps = **6.255 bits**.

- **pass:** ≤ **5.90** at 8,192 steps (0.35 better) → the tail was the lever; continue to unit (c).
- **fail:** ≥ **6.15** → the tail loss did not help; unit (c) (capacity) is the last unit, and if it
  also fails the stop rule ends the track.
- **cancel:** loss rising, NaNs, or the instrument check failing.

## Cost

One build plus 8,192 steps at the micro-batch-six rate (~42 k tokens/s if the loss is cheap; the
listwise term over `count` candidates may cost more, which is reported rather than hidden).

## Instrument check, first item: measured

`slots = vocabulary.div_ceil(CELLS) = 8192 / 256 = 32`, and a row's candidates are
`kept_cells × slots` = **8 × 32 = 256**. So, per row:

| quantity | count | share |
|---|---|---|
| vocabulary ranked by the metric | 8,192 | 100 % |
| candidates the writer offers | 256 | 3.1 % |
| candidates the margin hinge constrains | 8 | 0.1 % of the vocabulary, 3.1 % of candidates |

That is the mismatch in numbers: the loss separates a target from 8 candidates inside a 256-candidate
window, and is graded on a mean rank over 8,192.

It also settles the shape of unit (b): the listwise term can be expressed over the existing `(rows, 256)`
score tensor, so no new kernel and no selector change is needed to constrain all 256 candidates. The
remaining instrument items (non-zero gradient at maximum rank; loss and rank_bits agreeing on a short
run) are code checks to run at implementation time, not before.
