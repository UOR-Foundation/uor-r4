# D5-b address assignment: measured co-access and distance on the public M1 writer — 2026-12-04

- **Contributor:** outside contributor, from a fork ([contributing without lab access](../../contributing/OUTSIDE.md)).
- **Item:** [#2657](https://github.com/UOR-Foundation/uor-r4/issues/2657), roadmap item `d5b-coaccess-assignment`, under M5 ([#2033](https://github.com/UOR-Foundation/uor-r4/issues/2033)).
- **Decision:** [D38](../../integration/DECISIONS.md#d38--d5-split-d5-a-residency-and-d5-b-sparsity-owner-2026-10-18), the D5-a residency / D5-b sparsity split. The formulation is the memo at [`archive/ops/D5B_ADDRESS_ASSIGNMENT_MEMO.md`](../../../archive/ops/D5B_ADDRESS_ASSIGNMENT_MEMO.md).
- **Status:** a host instrument plus a serving access trace. The unchanged public M1 artifact was run on the public DEV split to record which cells it opens, and no score was computed. **No milestone claim. M5 stays 0/1.** Base commit `96e5d8619`.

## Negatives and limits first

- **The solved assignment is never served.** Moving a key to another cell changes what the M1 reader can admit. Its effect on admission, top-1 or replies would be a model change and needs its own GPU qualification (CHARTER §3.5). That effect is **NOT_RUN**.
- **The served reader reads far more than a turn's targets need.** On DEV it opens 8 cells per step, reads 126.5 writer rows per step and opens 44.0 distinct cells per turn (seed 1). That holds whatever the assignment. The workload measure below, "cells that hold one turn's targets" (7.7 under the current assignment), is a lower bound on what one turn needs. It is not the reader's measured read set. A lower objective is a property of placement, not a measured cut in served reads.
- **The current assignment was built for a different objective.** The [address-structured table](../../mechanisms/address-cells.md) places each word near its training predecessors, so that targets are reachable from the last word's cell. Stage T training then moved words: occupancy on the shipped board is 5 to 22 keys per cell, not the construction's quota of 16. Scoring that table on a co-access objective it was never fitted to is not a defect finding against it.
- **DEV is mostly not unseen.** 919 of the 1,226 DEV turns have a reply (target ids in order) that is also a TRAIN reply, and the solver is fitted on TRAIN. The tool therefore also reports the 307 novel DEV turns separately; that is the held-out read.
- **The memo's collision cost points the other way.** Same-cell co-access mass rises under the solved assignment (DEV: 6,185 to 18,021). The memo scores it as a cost. For per-token parameter sparsity it is the aim, since keys co-read in one cell need one cell opened. Both numbers are reported, and the sign is left to the owner's reading of D5-b.
- **One assignment, not two replications.** The seed-1 and seed-2 public trunks carry the same writer-cell table, so every workload number is the same for both seeds. Only the served trace differs (9,012 and 9,010 DEV targets admitted).
- **The turn memory in the item's scope was not used.** The scope names `crates/uor-r4-integer/src/stack/memory.rs`, but trained turn-memory artifacts are in the private store. This instrument uses the public M1 writer, a parameter memory addressed by a fixed E8-orbit codebook, which is the setting the memo describes. `memory.rs` is unchanged.

## What landed

- **`cargo xtask d5b-coaccess`** ([`xtask/src/d5b_coaccess.rs`](../../../xtask/src/d5b_coaccess.rs)):
  - **Pinned inputs.** It reads only the two public M1 trunks and the public `mw-balp` TRAIN and DEV splits, each pinned by SHA-256, and refuses any other bytes. The corpus rules are those of `uor_r4_discrete::corpus`: the UORT header, a binary mask, and eligible targets `p > 0`, not `<|bos|>`, mask 1. The eligible counts are pinned (2,425,925 and 14,287).
  - **Workload co-access, exported.** `A[k1, k2]` counts the turns in which keys `k1` and `k2` are both targets. A turn is a maximal run of consecutive eligible positions.
  - **Served co-access, exported.** `S[c1, c2]` counts the DEV steps at which the served reader opened both cells. Each step reads the causal window of up to 192 tokens that the M1 panel reads. The trace must reproduce seed 1's pinned 9,012 DEV admissions (`cpu-public-discrete-parity`) before anything is written.
  - **The objective uses the distance term.** `J = Σ_{k1<k2} A[k1,k2] · D[cell(k1), cell(k2)]`. `D` is the M1 reader's own cell metric: the L1 distance between the two cells' first orbit roots plus the L1 distance between their last roots (`address_distance`).
  - **Solver.** Swaps between keys in different cells keep every cell's occupancy. Acceptance is integer threshold accepting: a swap is kept when its change in `J` is at most a threshold falling linearly to 0 from the median uphill change. The seed is fixed, and the solver uses no exponential and no floating point. The fit uses TRAIN only.
  - **Comparison.** The current, solved and seeded shuffled (quota-preserving) assignments are compared on DEV, on the 307 novel DEV turns, and on TRAIN.
  - **Integer-only receipt.** All counts are integers, and means are reported in integer thousandths.
- **`xtask/Cargo.toml`** depends on `uor-r4-integer` with default features only (no `serving-wasm`, no CUDA).
- **Receipts:** [`receipt-seed1.json`](receipt-seed1.json) and [`receipt-seed2.json`](receipt-seed2.json). The matrices and the solved table are generated files. They are not committed; the receipts give their hashes.

## Inputs

| Input | Source | SHA-256 |
|---|---|---|
| `t16-frozen-zero-seed1-trunk.d11` | `caseyallard/uor-r4-m1-model` | `04652a3de8e966a23539b04fbd77c7d9872d9f13a541fcb224d48e766e2c147d` |
| `t16-frozen-zero-seed2-trunk.d11` | `caseyallard/uor-r4-m1-model` | `1b49e8bd823a1021e31de55c767111f9cf43807d3e6d007644e49281935877de` |
| DEV `tokens.u16` / `response_mask.u8` | `datasets/caseyallard/uor-r4-data`, `dev/` | `0919e90f…a6555b` / `a838bb1a…afb078` |
| TRAIN `tokens.u16` / `response_mask.u8` | `datasets/caseyallard/uor-r4-data`, `memory-dialogue/mw-balp/train/` | `3dee858f…17a4c8` / `b5e7352d…b949e3` |

The workload has 212,968 TRAIN turns (151,630 co-accessed key pairs, mass 14,403,914) and 1,226 DEV turns (19,664 pairs, mass 86,727). Of the DEV turns, 307 are novel (mass 39,581).

## Results

Solver seed 2657 with 4,000,000 swaps; 2,668,232 were accepted. The fit cut TRAIN `J` from 159,947,104 to 76,904,084 (−51.9%), and 4,050 of 4,096 keys changed cell. "Cells / turn" is the mean number of distinct cells holding a turn's target keys. "Rows / turn" is the writer rows of those cells.

| Workload | Assignment | `J` | vs current | Cells / turn | Rows / turn | Same-cell mass |
|---|---|---:|---:|---:|---:|---:|
| DEV, all 1,226 turns | current (M1) | 956,576 | — | 7.692 | 121.723 | 6,185 |
| | solved on TRAIN | 484,300 | −49.4% | 5.173 | 84.265 | 18,021 |
| | shuffled control | 1,218,932 | +27.4% | 10.856 | 174.689 | 319 |
| DEV, 307 novel turns | current (M1) | 447,224 | — | 11.150 | 174.199 | 1,928 |
| | solved on TRAIN | 267,552 | −40.2% | 7.961 | 131.225 | 4,932 |
| | shuffled control | 555,444 | +24.2% | 14.948 | 239.893 | 126 |

**Solver seeds.** Seeds 1 and 2 give DEV `J` of 489,020 and 483,668, novel-turn `J` of 266,560 and 265,096, and novel cells per turn of 7.678 and 7.567. The spread is under 2% of `J`.

**Served trace on DEV.**

| Artifact | Admitted targets | Writer rows / step | Cells opened / turn | Co-opened cell pairs |
|---|---:|---:|---:|---:|
| seed 1 | 9,012 (pinned) | 126.534 | 43.985 | 1,616 |
| seed 2 | 9,010 | 126.543 | 44.038 | 1,616 |

**Reading.** The data agree with this account:

- The current M1 table already places co-targeted keys closer than chance: the shuffled control costs 27% more on DEV and 24% more on novel turns.
- A distance-weighted assignment fitted on TRAIN lowers `J` by 40% on DEV turns the fit never saw. It also concentrates a turn's targets into about 29% fewer cells (11.15 to 7.96).

That is a measurement of placement under the objective, not of the served model. Whether a reader serving the solved table would admit as many targets is the NOT_RUN question above.

## Exports

| File | Bytes | SHA-256 |
|---|---:|---|
| `coaccess-workload-train.bin` | 1,213,064 | `8ddbbbb2331c35a99b90ab9672afb1a175b408208bb1451df204a3b0b83ac6aa` |
| `coaccess-workload-dev.bin` | 157,336 | `851f7a3a6adba229c3efaa2a60352bd029c7198d3321a5ed1f7b9ef9c7d9983d` |
| `coaccess-served-dev-cells.bin` (seed 1) | 12,952 | `d69baf9a8081853695f311079b9c3e7e3d0126bfe634558a738a3a8562c8e5b4` |
| `coaccess-served-dev-cells.bin` (seed 2) | 12,952 | `ef89529c2a63882f9529c28e8ba57b2ab34e53e575bc1d9334532a9498d95570` |
| `assignment-solved.u8` | 4,096 | `501c15a7bb82a615e4549ef58c42502d7b46ac43ffcbef874c131e726998d94a` |

The matrix format is `UORD5BCA`, then version 1 (u32), the index count (u32) and the entry count (u64), then `(i u16, j u16, count u32)` entries with `i < j`, little-endian and ascending. The solved table is one cell byte per key.

## Reproduce

Download the inputs above into `M1/` (the trunks), `DEV/` and `TRAIN/`, then run:

```sh
cargo run --release --locked -p xtask -- d5b-coaccess \
  --artifact M1/t16-frozen-zero-seed1-trunk.d11 --dev DEV --train TRAIN --out OUT
```

A run takes about 3 seconds on an i5-1235U laptop: the served trace (14,287 steps) and 4,000,000 swaps. Each run needs a new `OUT` directory, and an existing one is refused. A rerun into a new directory writes byte-identical exports and receipt.

## Checks

- **Tests.** The 9 `d5b_coaccess` unit tests pass. They cover:
  - the turn rule and `<|bos|>` eligibility;
  - corpus refusals;
  - pair counting and the export header;
  - `D` as a symmetric metric with a zero diagonal and positive off-diagonal;
  - the swap delta against a recomputed `J` over 500 swaps;
  - solver determinism, kept occupancy and no worsening;
  - the shuffled control;
  - the same-cell mass and integer thousandths.

  Of the 252 `xtask` tests, 250 pass. The 2 `archive_verify` failures also fail on unmodified `main` on this machine, so they predate this change.
- **Negative gates.** Each mutation below was applied and then reverted:
  - counting the swapped pair's own term in the swap delta fails 2 tests;
  - letting a masked `<|bos|>` be eligible fails the eligibility test;
  - a 64-token trace window makes the run refuse (8,987 admitted, not 9,012).
- **Lint and scans.** rustfmt is clean on the new file. `clippy -p xtask --all-targets -D warnings` reports no finding in it; its two findings are in `book_stage.rs` and `docs_relink.rs`, already on `main`. The new file has no hits for the banned-operation, credential or home-path terms of the [hard rules](../../contributing/HARD-RULES.md), and no floating point.
