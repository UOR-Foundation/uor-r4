# ORDER: end-to-end-integration, claude-516 (workstream E, Cayley-Dickson feasibility note; docs only)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md).

Coordinator, 2026-12-06T08:15:09Z, item 3 of three:

> Cayley-Dickson feasibility note (docs only): where quaternion/octonion products could replace butterfly pairs or the Hamilton-gate FF at lower integer-op count for equal quality, what the equal-quality test would be, and whether it is a model change (it is, so it needs a quality gate on dev-tune); no build yet.

## Scope

A note that reads the V4 kernel's operator counts and says where a Cayley-Dickson product (quaternion, 4 lanes; octonion, 8 lanes) could stand in for something that exists today, what it would cost in integer operations, synchronisations and shared-memory traffic, and what test would decide equal quality. It builds nothing and changes no bar, status or scope of any milestone. It is a model change, so any build needs its own ORDER with a pre-registered quality gate on dev-tune.

## Bars

None to pass: this is a docs unit. The note is accepted if every count in it can be checked against a named line of `butterfly_kernels_v4.cu` at the head it was written against, and if it names one test that could fail.

## Compute

None.
