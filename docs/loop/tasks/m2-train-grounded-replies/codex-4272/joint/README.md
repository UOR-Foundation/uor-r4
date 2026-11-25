# Joint prototype fit

The model uses the existing ordered width-one pair reader and unrestricted
width-three release locator. The entry pair starts four positions apart.
Entry uses at most 32 starts selected by the served iterator. Release uses
every width-three start on the same physical instruction. The fitter uses
the previous AOT mirror of the ordered Rust operator, along with the same
integer L1 distance for release. Equal nearest windows report the earliest
original slot. Equal distances across prototypes abstain. The deployed
writer, source addresses, cursor and token budget are bound by the packer.

## Training and control

Head order is admission (refuse/take), first role (home/job), home release
(stop/copy), job release (stop/copy). Each contrast supplies the same-family
class-0 and class-1 row. Only pairs with both available rows contribute to a
head. Admission and first-role support require a complete width-one pair.
First role also requires two labelled take rows. Release additionally
requires exact role and route labels plus the existing signed original
third-period replay witness on both rows. That witness is conditional on
the requested first role supplied at replay entry. Ordinary replay measures
whether the fitted entry actually selects that role and reaches release.

Each fold drops its entire wording family before collecting points or
scoring objective terms. The full fit uses all eight TRAIN families.
Census-only rows have no contrast membership and never enter either fit.

For each class and in-fold family, enumerate candidates in original row and
served-slot order. Retain the earliest origin of each exactly equal signed
i16 vector. Prefer points absent everywhere in the opposed in-fold class.
Take at most 16 points per family/class. If the preferred partition exceeds
that budget, sample offsets `floor(i * N / count)` for `0 <= i < count`,
where `count = min(N, budget)`. Otherwise keep the preferred partition and
fill remaining slots from the shared partition by the same rule. Sort the
sampled points by origin and deduplicate again across families, retaining
the earliest of the sampled origins. Each full class pool therefore has at
most 128 candidates. Each excluded-family class pool has at most 112.
All points are observed integer vectors and both fits use the identical
pools and contrast rows.

Given two prototypes, compare each prompt's nearest original windows.
Each prompt's signed margin is its wrong-class distance minus its
right-class distance. The objective first maximizes the count of true
contrasts with two strictly positive margins. It then maximizes the sum
of each contrast's smaller signed margin clipped to `[-64, +64]`. An
objective tie takes the earliest class-0/class-1 candidate indices in
row-major order. CUDA exhausts the Cartesian product of the two bounded
pools. The independent control chooses each class prototype separately
by minimizing its summed within-class distance minus summed opposing
distance. It breaks ties by the smaller within-class sum and then the
earliest candidate index. Class support is balanced by two-sided inclusion.
The selected indices and both costs are read back from the device.

## Wick interface

From the task source tree on Wick, build `device.cu` with AOT
`nvcc -std=c++17 -O3 -arch=sm_89`. Build this directory's Rust crate with
`cargo build --offline --locked --release` and an owned target directory.
The GPU stage runs the following commands under its lease. Create an
unused output directory containing empty `joint` and `independent`
subdirectories for each invocation.

```sh
joint-readback fixture FINITE_INPUT
joint-device fit FINITE_INPUT/pair.bin FINITE_INPUT/ending.bin FINITE_INPUT/pairs.tsv FINITE_OUT
joint-readback verify FINITE_INPUT/pair.bin FINITE_INPUT/ending.bin FINITE_INPUT/pairs.tsv FINITE_OUT
joint-readback check-fixture FINITE_OUT

joint-device fit TRAIN_PAIR.bin TRAIN_ENDING.bin TRAIN_PAIRS.tsv TRAIN_OUT
joint-readback verify TRAIN_PAIR.bin TRAIN_ENDING.bin TRAIN_PAIRS.tsv TRAIN_OUT
```

Packets use the previous bridge's little-endian format. Contrast TSV has
zero-based integers `head, class0_row, class1_row` with no header.
Synthetic fixtures contain eight complete families. Every device fit also
checks a fixed synthetic distance table distinguishing strict double-win
priority from clipped margin sum and independent rank. An all-zero table
checks deterministic tie resolution.

## Outputs

- `objectives.tsv` lists fold, head, eligible contrasts, unavailable
  contrasts, both pool sizes, joint candidate indices, joint double wins
  and clipped sum, independent indices, the independent choice's double
  wins and clipped sum, both independent difference costs, eight
  per-family eligible counts, and eight per-family expected counts.
- `candidate-pools.tsv` lists fold, head, class, candidate index, original
  row and original slot. The original projected packet preserves the i16
  coordinates at each origin.
- Each arm writes `fold-N-banks.json` for folds 0–7 and `banks.json` for
  the full bank. Each arm's `ending.json` is the legacy nine-fold array
  with full fold 8 last. `ending.json.words` preserves the same ending
  state and origins in little-endian words. `origins.tsv` lists fold,
  head, class, row and slot for every prototype.
- Each arm's raw `scores.tsv` uses the row's excluded-family bank.
  `train-full-scores.tsv` uses the full bank. Each line lists row, fold,
  head, predicted target, class-0 distance and slot, class-1 distance and
  slot. Missing values and abstentions use UINT32_MAX.
- Portable readback validates all chosen origins against eligible in-fold
  source geometry, compares the raw ending bank words and verifies every
  reported distance, slot and target against the served Rust readers.
  It writes `pairs-oof.tsv` and `pairs-train-full.tsv` with pair
  ordinals, witnesses, availability, both predictions, both signed
  margins, pair status and all four raw distance/slot values. Release
  projections may have raw geometry scores even when a signed release
  witness is unavailable. Such a contrast is reported as unobserved.

The Wick AOT build used NVCC 13.1.115 targeting SM89. Final device hash
`ff0bfb66fd165e6cae187a57cdd0490f67f993d0af5f397fbe1f3013018d1121`.
Generated SASS hash
`018e313f509436e975d6d5d4c68c125f289261b90547bfce49f0599a35fa39a5`.
Generated PTX hash
`a890e7deb395abfbb901ef0d8116156da75b9506a8de995e9cc3efdf527fa413`.
Both instruction streams use integer operators with no device divide or
floating-point/tensor/special-function opcodes. The executable's
`cuobjdump --dump-ptx` shows only ELF metadata. Its readback executable
hash is `257ea22c29d44313587c2d1dce3d9445535151591ae38658146f3cefc36604df`.

## Supplemental fixed bank audit

Build the updated readback with a separate target directory, preserving the
binary that ran in the GPU evidence packet. The supplemental command scores
only the chosen banks against their exact in-fold matched members. It uses
the served portable operators and never searches the pool or changes a bank.

```sh
joint-readback audit-selected MATCHED/pair.bin MATCHED/ending.bin MATCHED/pairs.tsv FIT NEW_RECEIPT
```

The audit reads the emitted candidate-pool manifest. It verifies eligibility,
pool bounds, ordering and deduplication, then matches each reported selected
index to its original row and slot. It reprojects that slot through the
served candidate iterator, or reads the original width-three start, and
checks exact signed integer coordinates against the bank. For each arm,
fold and head it recomputes support by family, unavailable pair count,
strict double wins, clipped minimum margin sum and abstentions from fixed
bank ranks. For the independent arm it also checks both selected
within-minus-between costs. The new directory preserves
`selected-points.tsv`, `objective-receipt.tsv` and `issues.tsv`. A mismatch
returns an error with the receipts retained.
