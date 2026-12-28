# R4 packed ternary rows

This isolated Cargo workspace contains one dependency-free Rust library, `r4-bitplanes`.
It encodes signed integer activations and evaluates one ternary row at a time.
The library uses caller-owned storage and forbids unsafe code. The repository's
existing engine, model formats and root Cargo workspace remain unchanged.

## Interface

A row has a positive and a negative mask, each with `ceil(columns / 64)` words.
Column zero occupies the low bit of word zero. A set bit contributes +1 or −1
respectively. Unset bits contribute zero. Both masks must have zero tail padding
and cannot share a set bit. The activation width must match the row exactly.

* `encode_int4` takes Q8 integers. Each sign has three consecutive planes for
  magnitudes 1, 2 and 4. The encoded magnitude is
  `min(7, (3 * abs(x) + 128) >> 8)`. `TernaryRow::dot_int4` returns the raw
  signed sum used before readout scaling. The caller retains the choice of
  scale, bias, clipping and candidate selection.
* `encode_sign` keeps only signs whose magnitude reaches
  `max(1, floor(sum(abs(x)) / (2 * columns)))`. It uses one plane per sign.
  `TernaryRow::project_sign` applies the original arithmetic shift
  `(signed_sum * row_scale_q15) >> 8`. Negative results round toward minus infinity.

The typed views distinguish the two encodings. The encoder overwrites every
output word and requires the exact buffer length. The width range is 1 through
`floor(i32::MAX / 7)`, so even three full magnitude planes fit a signed 32-bit sum.
Magnitude and scale arithmetic use wider intermediates to avoid wraparound.
Out-of-range scaled results and malformed inputs return typed errors.

## Source and scope

Adapted under MIT from Casey Allard's [R4 snapshot](https://github.com/Casey-allard/R4/tree/06a39da972db687e8dcf24b5803355c3c97850a0).
The source paths below are relative to `uor-r4-native/crates/uor-r4-core/src/`.

| Original source | Git blob | Adaptation |
| --- | --- | --- |
| [model.rs, lines 292–328 and 355–430](https://github.com/Casey-allard/R4/blob/06a39da972db687e8dcf24b5803355c3c97850a0/uor-r4-native/crates/uor-r4-core/src/model.rs#L292-L430) | `b8a6038c67eeaca153ddd5227e11dced9d9b48d0` | Signed Q8 encoding and ternary dot. The word loop replaces the original width-specific cases. |
| [lib.rs, lines 343–354 and 405–457](https://github.com/Casey-allard/R4/blob/06a39da972db687e8dcf24b5803355c3c97850a0/uor-r4-native/crates/uor-r4-core/src/lib.rs#L343-L457) | `192ce6c540573bc79fd04496faa1f3ef5d99a4cf` | Borrowed row layout, sign encoder and single-row projection. The matrix allocator and fixture generator are omitted. |

This component contains no model, corpus, trainer or device implementation.
It covers arithmetic only. Readout selection, end-to-end serving, device parity
and performance require separate evidence.

## Local checks

From this directory with Rust 1.97.1, run

```sh
cargo build --locked --offline -p r4-bitplanes --lib
cargo test --locked --offline -p r4-bitplanes --lib
```

The tests use constructed rows, integer reference sums, rounding boundaries,
partial and complete words, invalid inputs and signed scaling limits.
