# ORDER: end-to-end-integration, claude-464 (CUDA mirror of the advancing copy, then Gate 0e on Wick)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. Follows [claude-463](../claude-463/REPORT.md) and [claude-462](../claude-462/REPORT.md).

## Owner approval

At the end of claude-463, the [claude] top session asked: "Build the CUDA mirror, then run Gate 0e on Wick?"

Casey (owner) answered "Yes, mirror + Gate 0e" in that chat at about `2026-12-01T01:00Z` (the lab's next tool call read `01:00:13Z`).

The D94 freeze otherwise stays: no rented pod, no full-corpus run; training on Wick's own GPU only, at this unit's scale.

## Goal

The M2 headline: complete correct replies to told facts. claude-462 found that the pointer copies the first pieces of a held-out value and then stops ("pyridinium" → "pyridin"; M 17/64, W 2/64). claude-463 built the advancing copy on CPU. This unit asks whether a model trained with it finishes held-out values.

## Work

1. **CUDA mirror** in the claude-457 tool (`butterfly_kernels_v4.cu`, `cuda_backend.rs`):
   - `kv_on` bit 4 = advance (so `kv_on = 7`); no new kernel argument.
   - Workspace fields appended at the end, so existing offsets do not move: per-step cursor entries, weights and counts; the carried votes.
   - The cursor rule, the vote swap in `kv_copy_votes_dev` and the zero pick gradient in `kv_mix_backward_dev` follow `kv_advance_cursor`, `kv_copy_slots` and `kv_backward_step` exactly. The carried votes are cleared at a sequence start and at BOS.
   - The refusal in `CudaV4ButterflyEngine::new` is removed.
2. **Mirror checks on Wick**, before any training:
   - the existing GPU-vs-CPU replay tests pass unchanged with the flag off;
   - with the flag on, GPU training loss, gradients and eval scores equal the CPU path to the integer.
3. **Gate 0e:**
   - **Training:** retrain `kv-ptr` from `f0` with the flag on, using claude-462's data file and recipe unchanged (`gate0b-train`: 2,000 steps × 32, same learning rate, shifts and seed). `kv-ptr-adv-ablated` (gate held at 0) is made from the trained file.
   - **Controls:** claude-462's `nokv` and `kv-ptr` files and scores are reused. The held-out sets are byte-identical, so the comparison is exact.
   - **Scoring:** S, M, W, P and Q through `gate0b-replay --gpu` and the ordinary client, as in claude-462.
4. A one-page SHEET with a non-author FIT review comes before the training run.

## Native-space contract (D85)

- **State:** claude-463's `KvMemory.prev_votes` and `KvStepCache.cursor`, mirrored in the kernel workspace as integers.
- **Operator:** the CPU read is the reference, and the kernels mirror it step for step.
- **Replay oracle:** GPU == CPU on loss, gradients and eval scores, flag on and off.
- **Update:** unchanged AdamW over i16.
- **File:** header bit 3.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/**`
- `docs/loop/tasks/end-to-end-integration/claude-464/**`
- `docs/research/notebook/m4-serving.md` (one row)

## Stop list

- Never rent a pod. Never touch another session's GPU job or files; Wick's GPU is shared.
- No training before the mirror checks pass and the SHEET is rated FIT by a non-author.
- No change to the CPU operator, the recipe's numbers or the held-out sets.
- The HF token never goes to Wick. Never open `dev-test.*`.
- Whatever the result, stop after the report and propose at most one next step. A low score measures this configuration, not the mechanism (§4.1).
