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

## Implementation, mapped to the line

The change is confined to `native_vector_writer.rs::margin_rows`, which today does:

```rust
for _ in 0..rivals {                    // 8 iterations
    let rival = selected.gather(&at, 1)?;                // one candidate per iteration
    let hinge = rival.broadcast_sub(&target_score)?.affine(1., 1.)?.maximum(&zeros)?;
    losses.push(hinge);
    selected = ...;                     // mask the taken candidate
}
...
token_margin: Tensor::cat(&losses, 1)?.mean(1)?
```

Replace the loop with one listwise term over every admitted candidate. All operations are already
used elsewhere in this file, so no new dependency and no softmax (§3.2):

```rust
let rows = c.query.dim(0)?;
let count = selected.dim(1)?;                                  // 256
let zero = Tensor::zeros((rows, count), DType::F32, self.table.device())?;
let gaps = selected
    .broadcast_sub(&target_score)?                             // score - target score
    .affine(1., 1.)?                                           // + margin 1
    .maximum(&zero)?                                           // hinge, elementwise
    .mul(&available.to_dtype(DType::F32)?)?;                   // drop absent candidates
let denom = available
    .to_dtype(DType::F32)?
    .sum_keepdim(1)?
    .clamp(1e-12, f64::INFINITY)?;                             // avoid 0/0 on empty rows
let listwise = gaps.sum_keepdim(1)?.broadcast_div(&denom)?;    // mean hinge over all candidates
```

Then `token_margin: listwise.squeeze(1)?` in place of the `cat(...).mean(1)`.

Rank weighting (1/log2(rank+2)) is a second step, only if the flat listwise term moves the metric:
sorting per row is expensive and should not be in the first version.

## What must be checked before the 8,192-step run

1. It compiles and a 16-step run finishes without NaN.
2. `token_margin` on the same batch differs from the 8-rival value and is non-zero.
3. Perturb the lowest-scored admitted candidate of one row and confirm the loss moves (gradient
   reaches the tail).
4. Loss and `rank_bits` move together over 512 steps, or the disagreement is explained.

Only then the registered comparison: 8,192 steps, baseline 6.255, pass ≤ 5.90.

## Session boundary

This sheet is the handover. Nothing is running; the tree is clean at `SHEET_RIVALS = 8`; the change is
one function, with the exact tensor operations above.

## Result: a draw at 8,192, with a crossover

| step | weighted listwise | 8-rival baseline |
|---|---|---|
| 2,048 | 6.910 | 6.803 |
| 4,096 | 6.563 | 6.519 |
| 6,144 | 6.406 | 6.319 |
| 8,192 | **6.219** | 6.255 |

0.036 bits at the endpoint, against 0.155 of path-to-path variation: not a win. The shape is the only
signal — worse through 6,144, better at 8,192 — and `nearest` hits are lower (59,031 against 62,800),
so if anything is real it is in the tail, not the head. The uniform form was worse at every reading
(6.910 at 2,048 against 6.648-6.803).

Verdict: over 256 candidates the objective is not the lever by itself. The next lever is the writer's
readout capacity: `kept_cells` 8 of 256 cells and `slots` 32 bound what any objective can rank. That is
unit (c), and it is tested with the baseline objective so the capacity effect is isolated.

The weighting is reverted for that test; the code stays in the record here.
