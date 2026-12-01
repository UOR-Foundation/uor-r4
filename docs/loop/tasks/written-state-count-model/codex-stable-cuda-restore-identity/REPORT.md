# [codex] Make native CUDA checkpoint identity reproducible

## What did not work

[codex] Before this change, compiler elapsed-time lines changed the device
identity on rebuild even when ordinary executable images and geometry matched
(see #244). The archived pre-fix checkpoint still requires its original build
identity. This repair supplies no migration. The approved paired pilot also
lacked an eligible positive ordinary-client baseline in the records reviewed.
D94 subsequently made the UORBFY04 in-context read and Gate 0 the active path.

## What changed

[codex] The build retains byte-exact raw compiler reports as
`*-resources.raw.txt`. For the reports used in identity it omits only exact
ptxas elapsed compile-time records. It keeps resource usage, diagnostics, and
other lines verbatim. The existing strict device restore checks remain.

## Measurements

[codex] Two independent Wick AOT builds in separate target directories produced
identical full compiled identities. All 17 canonical resource reports
and all 17 emitted cubins matched byte-for-byte across the builds. The raw report
manifests differed. The common full source SHA-256 was
`74a2fcd2b113d028b31f0935e90c1f3be987ca56c6e1ac0faab3d0b81db580ab`.
The compiler outputs and manifests are preserved in the Codex Wick stage
`codex-stable-cuda.uq3NVNo6`.

## Checks run at the head

[codex] Host report regression tests passed 2/2, including a changed resource
entry, malformed timing, and a warning. Eight harness rules and the native-space
contract passed. Both Wick identity commands reported no CUDA context. No model
scoring, fitting, held data, or rental was used.

## Skills used

[codex] The native-space-cycle contract governs the unchanged strict native
restore boundary.

## Still open

[codex] A migration for an archived raw-report checkpoint would need its own
provenance and replay evidence. Gates for the active D94 model path remain as
recorded by the owner.

## Plain summary

[codex] Rebuilding the discrete trainer can now reproduce the device identity
without depending on how long the compiler took.
