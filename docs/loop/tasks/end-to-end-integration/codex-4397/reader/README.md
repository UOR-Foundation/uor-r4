# Fixed native-coordinate reader

Use the same reader independently at each of the three captured boundaries.
The CUDA fit computes the lower median (zero-based order statistic 15 of 32)
for every coordinate and original value ID. Prediction sums integer absolute
coordinate differences in 64-bit accumulators. Strict ties abstain. Calibration
and challenge each contain 64 rows. The blind phase accepts only a calibration
roster and observer tapes and supplies only challenge hidden words to prediction.

Build the Rust driver with `cargo build --locked --release --features physical`.
Build the AOT device module with `nvcc -arch=sm_89 --cubin kernel/reader.cu -o reader.cubin`.
Pin the physical device by setting `CUDA_VISIBLE_DEVICES` to its full UUID.
Hash every file argument with SHA-256 and keep artifacts in a fresh directory.

```text
v4-geometric-reader planted CUBIN CUBIN_SHA UUID PLANTED_OUT
v4-geometric-reader blind BOUNDARY CUBIN CUBIN_SHA UUID CAL_OBSERVER CAL_SHA CAL_ROSTER CAL_ROSTER_SHA CHALLENGE_OBSERVER CHALLENGE_SHA BLIND_OUT
v4-geometric-reader grade BLIND BLIND_SHA CAL_OBSERVER CAL_SHA CAL_ROSTER CAL_ROSTER_SHA CHALLENGE_OBSERVER CHALLENGE_SHA CHALLENGE_ROSTER CHALLENGE_ROSTER_SHA GRADE_OUT
```

Boundary is `requested`, `both`, or `full`. Freeze the hashes of all three
blind tapes before opening challenge truth for grading. The grader checks the
boundary prefixes against the original roster and replays every prototype,
distance and original-ID election with an independent Rust oracle. Pair counts
use the requested, rival and prior bit flips separately. Each stratum includes
the number of pairs, both-correct count, changed-winner count, changed-correctness
count and pairs with an abstention. The supplied-value control is an answer
oracle. The zero control uses two equal zero prototypes.
