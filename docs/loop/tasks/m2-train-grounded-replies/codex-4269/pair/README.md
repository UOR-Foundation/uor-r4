# Directed instruction-window pairs

Each candidate reads two width-one Cl(0,6) windows with a four-token gap between their starts. For at most 32 valid starts, the reader uses every start. On a larger support of size `n`, candidate `i` starts at `floor(i * n / 32)`. The selected slot is the physical first-window offset relative to the bounded instruction. A cross-target distance tie or missing pair abstains.

Admission and role each train two representative pairs on Wick. For a target, every in-fold candidate from that target is eligible. Take its nearest distance on each in-fold query that has a pair, then minimize mean same-target distance minus mean other-target distance by integer cross products. Break objective ties by smallest same-target distance sum, then earliest row and candidate slot. The stored support counts labelled same-target queries with a valid pair. A positive admission row can carry an absent role label when the required opening source is unavailable. Each excluded-family bank drops the whole family from candidates, objective and support.

Ordered scores compare the first and second vectors in physical order. Permuted scores canonicalize each query pair and each trained prototype by lexicographic signed-coordinate order. They are invariant to an exchange within any candidate pair. This comparison keeps the pair locations, fitted points, two distances per comparison and number of candidates fixed. The support itself still encodes the four-token gap, and a token can participate in multiple pairs. The swapped-query witness exchanges only the query endpoints, then compares them to ordered prototypes.

## Wick commands

```sh
cargo build --locked --release --manifest-path pair/Cargo.toml --target-dir "$RUN/target"
nvcc -std=c++17 -O3 -arch="$WICK_ARCH" pair/device.cu -o "$RUN/pair-cuda"
"$RUN/target/release/window-pair" finite "$RUN/pair-cuda" "$RUN/pair-finite"
"$RUN/target/release/window-pair" fit "$RUN/pair-cuda" "$RUN/train.words" "$RUN/pair-fit"
"$RUN/target/release/window-pair" score "$RUN/pair-cuda" "$RUN/held.words" "$RUN/pair-fit/banks.json" "$RUN/pair-held"
```

Input starts with a little-endian u32 row count. Each row has four little-endian u32 values for family, admission target, role target and width-one window count. It then stores each projected feature as 32 little-endian i16 coordinates. Training family ordinals are contiguous starting at zero. Admission is 0 or 1, role is 0 for home, 2 for job or UINT32_MAX for an absent label. Score packets set all three metadata values to UINT32_MAX.

Fit writes `banks.json` with the full `admission` and `role` banks. Both stages keep the device's raw scores and the Rust readback in row, bank and mode order. The bank order is admission then role. The mode order is ordered, permuted then swapped. Fit's reported scores use the excluded-family bank corresponding to each row. Raw score fields are target, distance, first slot, votes, both target distances and both target slots. Readback validates every raw word against the shared Rust scorer. Fit separately checks the returned prototypes against the actual TRAIN vectors at recorded origins and verifies the family exclusion and support count. Full writer replay is supplied by the ordinary evaluation in the parent unit.
