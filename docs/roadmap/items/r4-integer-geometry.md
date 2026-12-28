---
id: r4-integer-geometry
title: Transfer checked integer E8 and binary icosahedral tables from R4
milestone: M4
area: mechanism
status: done
open_to: lab
needs_gpu: false
depends_on: []
scope: [r4/SOURCE.json, r4/IMPORTS.json, r4/uor-r4-native/Cargo.toml, r4/uor-r4-native/Cargo.lock, r4/uor-r4-native/README.md, r4/uor-r4-native/crates/uor-r4-core/Cargo.toml, r4/uor-r4-native/crates/uor-r4-core/src/lib.rs, r4/uor-r4-native/crates/uor-r4-core/src/hopf2i.rs, r4/uor-r4-native/crates/uor-r4-core/src/weight_codes.rs, docs/loop/tasks/r4-integer-geometry/**]
---

## Why it matters

An icosian address encodes both a base and a phase. Reversing their multiplication order can silently change the addressed element. Contributors need a checked way to recover the original address and compare two elements using integer arithmetic.

## What is missing

**Completed 28 December 2026.** [PR #4668](https://github.com/UOR-Foundation/uor-r4/pull/4668) closed [#4667](https://github.com/UOR-Foundation/uor-r4/issues/4667). The [component report](../../loop/tasks/r4-integer-geometry/codex-4672/REPORT.md) records all 14,400 ordered pairs and controls for reversed multiplication and exchanged phases. [Harmonic attention](r4-harmonic-attention.md) is the next separate transfer. Model behavior and M4 qualification remain open.

### Original scope

Add the table API to the [isolated R4 workspace](../../../r4/uor-r4-native/README.md) under [D98](../../../PLAN.md). Keep the 240 E8 roots and their zero sentinel distinct from the 120 elements of the binary icosahedral group. Preserve the existing bit-plane and vocabulary selection interfaces.

## Cancel if

Stop for an equivalent implementation in this workspace, conflicting ownership, unverifiable source rights, a new dependency, private inputs or any change to the default engine or model format.

## Done when

- Add a dependency-free, unpublished Rust library with checked public addresses. Keep table storage private. Register only this member in the isolated workspace and update its lockfile.
- Return twice the E8 dot product in signed integers. Preserve zero address 240. For icosians return the two integer coefficients of twice the dot product in the basis 1, φ. Check signed extremes against independent arithmetic.
- Round-trip all 120 addresses through 30 bases and four phases. Verify the left cosets qC₄ with right multiplication in order q, qi, −q, −qi. Check relative elements a⁻¹b, identity, antipode, twelve neighbors and shortest-path distances.
- Demonstrate rejection of unused addresses and invalid base or phase values. Include a constructed case that can distinguish reversed relative multiplication or a swapped phase order.
- Pin the source inventory and record the four adaptations, retained credits and applicable terms under the [import check](../../../.github/workflows/r4-import.yml). Run the locked workspace build and tests offline. State the limits of the component evidence. Model behavior, client parity and M4 qualification remain open.

## How to start

Use the pinned source files below and public integer fixtures. Keep the work inside the registered paths. Leave quantizers, model loading, training, serving integration and the root Cargo workspace unchanged.

## Rules that apply

Follow the [charter](../../../CHARTER.md), [active plan](../../../PLAN.md) and [contributor guide](../../../CONTRIBUTING.md).

## Sources

[Original codebooks](https://github.com/Casey-allard/R4/blob/06a39da972db687e8dcf24b5803355c3c97850a0/uor-r4-native/crates/uor-r4-core/src/weight_codes.rs) · [Original group operations](https://github.com/Casey-allard/R4/blob/06a39da972db687e8dcf24b5803355c3c97850a0/uor-r4-native/crates/uor-r4-core/src/hopf2i.rs) · [Import review](https://github.com/UOR-Foundation/uor-r4/pull/4665) · [M4](https://github.com/UOR-Foundation/uor-r4/issues/2032)
