# Serving parity: the session was right, the oracle decoded another model (21 Nov 2026)

## The reading

`fbs-pick` over 24 positions, after the fix below:

| snapshot | run | agreement with the reference |
|---|---|---|
| `bs-snap.json` | S6-base-s2, `objective=nearest` | **24 / 24** |
| `b-snap.json` | S6-base-s1, `objective=nearest` | **24 / 24** |
| `L6-ask-s2.snapshot.json` | S6-ask-s2, trunk only | **24 / 24** |

The earlier reading was **2 / 24**. It was reported as the served writer picking from one cell, and the
all-zero kept cells were read as evidence of a broken address. Both readings were wrong.

## What was actually wrong

The run trained with the `nearest` objective (`config.json`), so its decode is the whole table's
L1-nearest token, and `IntegerStackSession` serves exactly that. The float reference in
`FbsTrunkSnapshot::forward_f32_each` decoded through `fbs_native_writer` — the 256-cell writer — for
every snapshot, whatever its objective. `fbs-pick` was therefore comparing:

- the session's whole-table nearest pick, against
- the reference's pick from 8 cells' rows.

Two decoders, not two arithmetics. The zeros in `kept_cells` are what the nearest path writes
(`native_kept.fill(0)`); they never indicated a broken cell address.

## The fix

`forward_f32_each` now chooses the decode from the snapshot's own `readout_nearest`:
`fbs_nearest_writer` scans every row for the minimum L1 to the final query, ties to the smaller
token id, and keeps no cells. This is the trainer's `nearest` decode (`nearest_scores`), and it is
the decode `stack_whole_table_nearest` already served.

The centroid writer address stays in the artifact (`StackShape.writer_address`) and in the session's
`stack_native_writer`, for a `cell` or `voronoi` objective. It does **not** decide a nearest decode,
which is why recording it could not move this number.

## Reproduce

```sh
cargo build --release --locked -p uor-r4-integer --features serving-wasm --bin fbs-pick
./target/release/fbs-pick SNAPSHOT.json --sequence 24 --show 0
```

`fbs-pick` exports the snapshot through the legacy artifact path, parses it, and steps the same input
through the integer session and the float reference.

## What this changes, and what it does not

Changed: the served integer arithmetic is now proven equal to the float reference on these runs.
The 2/24 figure and the "session picks from one cell" diagnosis are withdrawn.

Not changed: the model's own replies. The trainer's step-8192 samples (`samples.md`) still echo the
prompt and loop:

```
true:  The complement of \(\angle A\) is \(90^\circ - 35^\circ = 55^\circ\).
model: If $\angle A=35^{\circ}$, then the complement of the complement of the complement ...
```

That is a property of a 6-layer, width-256 model at 0.22 epochs, and the gate must measure it as
such. The serving path no longer hides it.

The ask-head arithmetic keeps its earlier reading (7,543 / 7,947 of 8,192 against the quantized
reference); `fbs-pick` exports and compares the trunk only, so it cannot confirm or disturb that
number.

## The gate this run cannot answer

The run's DEV panel — the 101,175 targets in `S6-*/config.json` and `samples.md` — was passed with
`--dev` and lived in the pod's `/workspace` only. It was not written into the run directory, so it
died with the pod. The two `samples.md` prompts are the only held-out prompts that survive.

The next run must therefore:

1. write the DEV split's `tokens.u16`, `response_mask.u8` and their SHA-256 into `OUT/dev/` before
   step 0, so the teacher replies that the gate compares against outlive the pod; and
2. record the dev source and hashes in `config.json`.

Until then, teacher agreement, non-echo and novelty on held-out conversations cannot be measured for
these checkpoints. A panel built now from the corpus would not be held out, because 0.22 epochs of
uniform 512-token windows covered most of it and the sampler's windows were not recorded.

