# ORDER: end-to-end-integration, claude-499 (workstream E, unit E4: per-kernel GPU training profile of the Stage 2 configuration)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). Workstream E (D95). Owner 5 Dec 15:27Z: "we should always be optimizing our training to be faster". PM coordinator brief 5 Dec 17:33Z: after E2 and E3, run the per-kernel GPU training profile. Coordinator 19:47Z: run it now on Vast pod `vast-64285608` rather than wait for Wick's card. This is not a bar, status or scope change.

## Question

Where does a training step of the Stage 2 configuration spend its GPU time? The answer is a ranked list of kernels, memory copies and CUDA API calls, measured on the real configuration, and it names the next training-speed unit.

## Run

- **Binary:** claude-488's CUDA build of `butterfly-v4` (source `9cc91e06`, the same kernel source as main `f933fa1a`). It is copied unchanged from Wick (sha256 `c995ad6d…`).
- **Arguments:** Stage 2's own argv, with three changes:
  - 3,276,800 pretrain tokens (100 steps of 64 × 512);
  - 1 stage;
  - outputs under the run folder.
- **On `vast-64285608` (RTX 4090), under the claude GPU pool lease:**
  1. A plain run, for tok/s without the profiler.
  2. `nsys profile --trace=cuda,osrt --sample=none`, then `nsys stats` for `cuda_gpu_kern_sum`, `cuda_api_sum` and `cuda_gpu_mem_time_sum`.
- **On Wick:** the same two runs after Stage 2's process exits, as a cross-check.
- **Co-tenants:** the GPU's other tenants are recorded before and after.
- **Follow-up added during the unit:** the same plain run at batch 128 and 256, same tokens, to test whether throughput is occupancy-bound. ptxas `-v` is run on the kernel source as a static check.

## What a result means

- This is a measurement, not a training claim. No checkpoint from it is used, and no bar or milestone rests on it. It is a throughput check of an existing build, so it needs no §4.5 pre-registration.
- **Output:**
  - the top kernels by total GPU time, with their share;
  - host-device copy time and API time;
  - the plain-run tok/s;
  - the scaling with batch.
- **Instrument limits:** shares cover this process's GPU time only, and the pod is a different 4090 from Wick's.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-499/**`
- One row in `docs/research/notebook/m4-serving.md`, which holds the GPU training-speed rows (claude-485).

Cost: about 40 min on `vast-64285608` at $0.893/h (under $1).
