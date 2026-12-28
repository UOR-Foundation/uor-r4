---
id: r4-csr-readout
title: Transfer integer vocabulary selection and recalled-token scoring from R4
milestone: M4
area: serving
status: done
open_to: lab
needs_gpu: false
depends_on: []
scope: [r4/uor-r4-native/README.md, r4/uor-r4-native/crates/r4-bitplanes/src/lib.rs, r4/uor-r4-native/crates/r4-bitplanes/src/readout.rs, r4/uor-r4-native/crates/r4-bitplanes/src/readout_tests.rs, docs/loop/tasks/r4-csr-readout/**]
---

## Why it matters

A token can win through recall even when its cell was never selected. A caller needs to distinguish that outcome from ordinary ranking and from a full scan caused by empty cells.

## What is missing

**Completed 28 December 2026.** [PR #4664](https://github.com/UOR-Foundation/uor-r4/pull/4664) closed [#4663](https://github.com/UOR-Foundation/uor-r4/issues/4663). The [isolated reader](../../../r4/uor-r4-native/README.md) reports the ordinary winner, the recalled winner and full-scan fallback. See the [constructed comparison](../../loop/tasks/r4-csr-readout/codex-4667/REPORT.md) and the [centroid ordering check](../../loop/tasks/r4-csr-readout/codex-4668/REPORT.md). Model loading, runtime integration, client parity, quality and M4 qualification remain open.

### Original scope

[The packed rows](../../../r4/uor-r4-native/README.md) supply dot products. Transfer the next operation from the pinned R4 source under [D98](../../../PLAN.md). Preserve the original engine and model formats. This is an isolated component of M4.

## Cancel if

Cancel if main already provides the selector in this workspace, attribution cannot be verified, the component needs private inputs or a new dependency, or the change would switch a default route.

## Done when

- Check the CSR version, dimensions, signed planes, cell boundaries, partition and supported score range. State any restrictions relative to the original.
- Preserve signed scaling, both levels of tie breaking, mixed empty and populated cells, empty selection fallback and the saturating recalled-token boost. Expose the winner before and after recall.
- Compare constructed packed inputs, token IDs and scores with the original code. Include extreme activations and a nonzero cell bias that changes admission.
- Demonstrate a fault that the check rejects. Omitting recall must change the expected winner in a case where the recalled token lies outside the chosen cells.
- Build and test the isolated workspace offline. Preserve source attribution and distinguish component evidence from model quality, device parity and milestone qualification.

## How to start

Use the borrowed rows from [#4657](https://github.com/UOR-Foundation/uor-r4/pull/4657). Start with public integer fixtures. Keep the image loader, teacher, training artifacts and default engine outside this change.

## Rules that apply

Follow the [charter](../../../CHARTER.md), [active plan](../../../PLAN.md) and [contributor guide](../../../CONTRIBUTING.md).

## Sources

[Original selector](https://github.com/Casey-allard/R4/blob/06a39da972db687e8dcf24b5803355c3c97850a0/uor-r4-native/crates/uor-r4-core/src/p3_csr_distill.rs#L248-L326) · [M4](https://github.com/UOR-Foundation/uor-r4/issues/2032)
