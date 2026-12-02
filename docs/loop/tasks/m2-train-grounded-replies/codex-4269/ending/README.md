# Single-prompt release locator

At the physical third-period release, use the ordinary post-declaration ordered
Cl(0,6) projection. If it has `N` complete width-three windows, compare its
last `k = min(8, floor(N/2))` starts, its first `k` starts, and all `N`
starts. The short and odd cases leave the overlap empty. No new prompt field
carries the ending address. The left-edge region is an equal-budget ablation.
Its words may vary across a pair. Trailing prose can move ending evidence
outside the right slice, so the suffix hypothesis has a direct failure case.

The GPU fits one observed integer point per route from TRAIN only. Both
candidate and query minima use the right slice during fit. Candidate rank
minimizes the same-label sum, maximizes the other-ending sum within the same
physical role on a tie, then chooses the earliest input row and slot.
Support counts eligible same-route training rows. Each fold excludes its
entire family, including its candidate points. The full fit uses every
TRAIN family. Both short-window arms and unrestricted use the same fitted
role bank at evaluation.

## Wick interface

Build on Wick with AOT CUDA, then run `ending finite` under the shared GPU
lock. This finite fixture covers counts 0, 1, 4, 5 and 23, disjoint equal
ranges, absolute offsets, a strict control reversal, an unrestricted
cross-route tie and unsupported classes.

```sh
nvcc -std=c++17 -O3 -arch=sm_89 ending/device.cu -o ending-device
ending-device finite
ending-device fit TRAIN_INPUT FIT.json TRAIN_SCORES.jsonl
ending-device score MASKED_INPUT FIT.json SCORES.jsonl
```

Input starts with a little-endian u32 row count. Each row carries
`[family, route, original-key witness, window count]` as u32 words, followed
by the complete width-three i16[32] coordinate vectors from the ordinary
frame. Route slots are home-stop, home-copy, job-stop and job-copy.
A missing or inapplicable training route uses u32::MAX. Evaluation input
sets both family and route to u32::MAX and witness to zero. Scoring compares
each role-specific bank independently. The authenticated serving state
determines whether a release was reached and which bank actually ran.

`FIT.json` contains one record per fold with both canonical Rust Banks and
four `fit_witnesses` entries in route order. A witness is the original
training row and window offset. `FIT.json.words` carries the same fit for
device readback, including exact support and witness values. Bind both
files by hash. Scoring emits one row per input record with original frame
row ordinal, fold and three comparisons. Each comparison has half-open
`range`, four `distance` and `offset` words, and two `target` words. Missing
values and ties use u32::MAX. Equal-distance windows choose the earliest
original offset, while equal-distance routes have no winner. Compare the
GPU range, route minima, offsets and targets exactly with the portable Rust
reader. Operational evidence additionally requires the original writer
trace and source address replay with authentic third-period release.

The portable differential uses the served Rust ranker on the same packet.
Use `train` for excluded-family ranks and fit provenance, or `score` for
masked frames using the full fit.

```sh
cargo run --release --locked --manifest-path ending/Cargo.toml -- \
  train TRAIN_INPUT FIT.json TRAIN_SCORES.jsonl
cargo run --release --locked --manifest-path ending/Cargo.toml -- \
  score MASKED_INPUT FIT.json SCORES.jsonl
```
