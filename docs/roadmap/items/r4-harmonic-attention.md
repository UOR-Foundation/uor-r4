---
id: r4-harmonic-attention
title: Transfer integer harmonic attention weights over nine icosian classes from R4
milestone: M4
area: mechanism
status: ready
open_to: lab
needs_gpu: false
depends_on: [r4-integer-geometry]
scope: [r4/IMPORTS.json, r4/uor-r4-native/README.md, r4/uor-r4-native/crates/uor-r4-core/Cargo.toml, r4/uor-r4-native/crates/uor-r4-core/src/lib.rs, r4/uor-r4-native/crates/uor-r4-core/src/s3_harmonics.rs, r4/uor-r4-native/crates/uor-r4-core/src/s3_harmonics/tests.rs, docs/loop/tasks/r4-harmonic-attention/**]
---

## Why it matters

A head looks up a coefficient by the class of the relative element q⁻¹k. Swapping two class indices can preserve the class counts while changing which past keys receive weight. Inserting the current key too early lets a position attend to itself.

## What is missing

Extend the [isolated integer tables](../../../r4/uor-r4-native/README.md) under [D98](../../../PLAN.md). Start with indexed queries and keys, Q8 gains and nine supplied Q10 coefficients per head. Return Q14 weights and advance the key history. Keep this integer Rust library dependency-free and unpublished.

## Cancel if

Stop if equivalent work already exists, paths have competing writers, rights cannot be verified, or the transfer requires private inputs, a new dependency or changes to the default engine or model format.

## Done when

- Check all 120 × 120 relative classes against an independent four-coordinate dot product in ℤ[φ]. Verify the nine columns in source order and the restricted SU(2) characters for degrees 0 through 8 against independent exact values.
- Reject indices above 119, gains above 1024 and coefficient −32768. Preserve accepted coefficients exactly. Multiply the two gains and coefficient in signed 64-bit arithmetic, shift right by 18, clamp to 0 through 1024 and cube. Divide each mass shifted left by 14 by the sum of masses plus 2²², rounding down.
- Score up to 64 strictly past keys newest first, zero unused slots, then insert the current key. Compare every slot against a wider integer reference over an asymmetric stream spanning two wraps. Cover all nine classes, empty history, eviction, zero, negative and saturated scores. A full window of saturated scores must return 255 in every slot.
- Show that the reference rejects both an exchange of equal-size class columns and insertion of the current key before scoring. Keep the failing diagnostics and the restored result.
- Record retained excerpts, credits, terms and changes under the [import check](../../../.github/workflows/r4-import.yml). Build and test the locked workspace offline using public constructed inputs. Document the per-head history and shared lookup costs.

## How to start

Confirm one writer per path on the [roadmap](https://github.com/UOR-Foundation/uor-r4/issues/2028). Check the source against the [inventory](../../../r4/SOURCE.json) and verify ownership of each retained excerpt. Preserve casey-allard’s credit and identify new adapter authors separately. Casey’s MIT authorization covers only Casey-owned material.

Leave quantization, the directional Wigner branch, the Q15 scorer, value mixing, gates, expert routing and learned harmonic expert weights separate. This component does not establish model behavior, recovery, native and browser parity or M4 qualification.

## Rules that apply

Follow the [charter](../../../CHARTER.md), [active plan](../../../PLAN.md) and [contributor guide](../../../CONTRIBUTING.md).

## Sources

[Class order and characters](https://github.com/Casey-allard/R4/blob/06a39da972db687e8dcf24b5803355c3c97850a0/uor-r4-native/crates/uor-r4-core/src/s3_harmonics.rs#L151-L211) · [Past-key weights and history](https://github.com/Casey-allard/R4/blob/06a39da972db687e8dcf24b5803355c3c97850a0/uor-r4-native/crates/uor-r4-core/src/s3_harmonics.rs#L1684-L1742) · [Integer geometry](https://github.com/UOR-Foundation/uor-r4/pull/4668) · [M4](https://github.com/UOR-Foundation/uor-r4/issues/2032)
