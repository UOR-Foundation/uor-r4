# ORDER: end-to-end-integration, claude-517 (workstream E, unit E15 stage 1: where the backward pass spends its cycles)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md).

Coordinator, 2026-12-06T08:15:09Z, item 2 of three:

> E15 backward pass (68-79% of the step, ~4x forward per layer): per-operation cycle counters inside the backward of one layer (butterfly adjoint, Givens dbeta, rmsnorm adjoint, gradient atomics, spills/local memory traffic), then pick the largest and write the ORDER. Candidates to evaluate: gradient atomics contention, recomputation that could be cached from the forward, register spills.

This unit changes no bar, status or scope of any milestone, and changes no production code. It measures, picks the largest operation, and files the ORDER for the fix as `NEXT-ORDER-claude-518.md` in this folder (the builder files it as `claude-518/ORDER.md` when it starts).

## Bars

None to pass: measurement. Each number must come from a run whose status line is in `evidence/`, on a build whose only change from main's kernel is the counters (the patches are in `evidence/`). A counter build must train at the same tok/s as main (within 1%) or its overhead is stated.

## Method

- `clock64()` deltas read by thread 0 after a `__syncthreads()` at each section boundary of the layer loop in the backward (`butterfly_kernels_v4.cu`, the loop `for (int li = l_hi - 1; ...)`), accumulated per block, printed by block 0 at kernel end. Run with `UOR_BFY_PAIR=0` so one block holds the whole layer loop.
- The PKM backward is split three ways by extra marks inside it (route recompute, value loop, thread-0 key-gradient section).
- Gradient atomics are measured by a second build that replaces `atomicAdd` on the gradient buffer with a plain store (numbers wrong, timing only).
- Shapes: d512 l10 sk32 batch 64 (the claude-514 shape) and d1024 l6 sk64 batch 64, 1,310,720 tokens, one rented 4090; the same builds on a 5090 for the totals.

## Compute

The 4090 pod of claude-515 (`vast-64369383`, $0.869/h; 17 minutes of GPU time here) and GPU 0 of the pool 2×5090 pod `vast-64315298` (7 minutes), no new pod.
