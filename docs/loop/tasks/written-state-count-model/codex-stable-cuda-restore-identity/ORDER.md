# [codex] Make native CUDA rebuilds reproducible for checkpoint restore

Lab: codex. Item: [written-state-count-model](../../../../roadmap/items/written-state-count-model.md), #174, supporting #73.

## Cancel probe

Compare two retained build receipts and the ptxas reports from #244. Verify
that executable images and geometry match and timing lines differ. Preserve
the existing strict restore check. The owner's approved paired-commit pilot
requires both a stable device build and a positive ordinary-client baseline.
This unit repairs the build prerequisite. No optimizer change or fit dispatch.

## Scope and done when

Retain compiler resource reports byte-identically for audit. Derive the
resource reports bound into device identity by omitting only exact elapsed
compile-time records. Prove two independent Wick sm_89 builds with identical
source and toolchain have the same full compiled identity, including cubins
and reports. Verify resource lines and diagnostics remain intact and a change
to a retained resource line changes the bound bytes. No CUDA context, model
data, scoring, training, or rental in this unit.

Native state and operator paths are unchanged. The build identity still binds
the ordinary CUDA/host sources, AOT bytes and geometry used by the D11
transition. No checkpoint hash is rewritten and legacy restore admission
continues to require its original binding. The checks compare compiler
identities and bytes, with no model replay or qualification claim.
