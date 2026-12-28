# R4 native libraries

The isolated Cargo workspace contains two dependency-free libraries. Use `r4-bitplanes` for signed rows and vocabulary selection. Use `uor-r4-core` for the integer tables below. Training, quantization and end-to-end serving remain separate.

## Integer geometry

Construct `uor_r4_core::Tables::default()` once and reuse it. The constructor builds the group and distance tables.

| Operation | Inputs | Result |
| --- | --- | --- |
| `root_dot` | E8 address 0–239 and eight signed integers | Twice the dot product. Address 240 is the zero sentinel. |
| `icosian_dot` | Binary icosahedral address 0–119 and four signed integers | The pair `(a, b)` represents twice the dot product as a + bφ, with φ = (1 + √5)/2. |
| `base_fiber` and `address` | One icosian address, or a base 0–29 and phase 0–3 | Convert between the two indexings. An invalid base or phase returns `None`. |
| `relative` | Two icosian addresses a and b | The address of a⁻¹b. |
| `neighbors` and `distance` | One or two icosian addresses | The 12 neighbors or the fewest steps along those edges. |

Invalid root or icosian addresses return `InvalidAddress`. Each base represents a left coset qC₄. Multiplication on the right by the four elements of C₄ gives the phase order q, qi, −q, −qi.

The [import record](../IMPORTS.json) identifies the adapted source files and credits. The [source inventory](../SOURCE.json) describes the full incoming snapshot. Only the registered subset is included here.

## Packed ternary rows

The following interface and scope apply to `r4-bitplanes`.
It encodes signed integer activations and evaluates one ternary row at a time.
The readout module combines those rows for vocabulary selection.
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
| [p3_csr_distill.rs, lines 55–165 and 248–326](https://github.com/Casey-allard/R4/blob/06a39da972db687e8dcf24b5803355c3c97850a0/uor-r4-native/crates/uor-r4-core/src/p3_csr_distill.rs#L55-L326) | `72697d0dea0fc4d2a79e9303f7f207150fb71232` | Borrowed CSR v1 table checks, two-stage readout and optional recall boost. |

## Vocabulary selection

Pass the CSR version and unpacked fields. Only version 1 is accepted. Supply 256 cell
rows and a nonempty vocabulary of the same width, divisible by 64. Offsets
split a permutation of all token IDs. Construction uses one temporary byte per
token. Neither the input planes nor the permutation are copied.

Both stages evaluate ((dot × scale) >> 8) + bias with a signed shift. Invalid
shapes, overlapping signs, invalid partitions and overflow of the signed
32-bit shifted product or biased sum return errors. Choose 1 to 16 cells.
Lower IDs win ties. Scan all
tokens if the selected cells are empty. A valid recalled ID competes even when
it lies outside the selected cells, with a saturating addition of 2048.
The original routine's empty vocabulary sentinel is outside this interface.
The decision exposes the winner before recall, the final winner and whether
the empty selection forced a full scan. The caller supplies the recalled ID.

This component contains no model, corpus, trainer or device implementation.
End-to-end serving, device parity and performance require separate evidence.

## Local checks

From this directory with Rust 1.97.1, run

```sh
cargo build --locked --offline -p r4-bitplanes --lib
cargo test --locked --offline --workspace --lib
```

The tests use constructed rows, integer reference sums, rounding boundaries,
partial and complete words, invalid inputs and signed scaling limits.
