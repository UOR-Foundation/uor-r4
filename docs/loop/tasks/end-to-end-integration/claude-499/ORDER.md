# ORDER: end-to-end-integration, claude-499 (workstream E, unit E4: per-kernel GPU training profile of the Stage 2 configuration)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). Workstream E (D95, owner 5 Dec 15:27Z: "we should always be optimizing our training to be faster"). PM coordinator brief 5 Dec 17:33Z (ops rule, PR 4514): after E2 and E3, run the per-kernel GPU training profile on Wick once Stage 2 frees the card. Not a bar, status or scope change.

## Question

Where does a training step of the Stage 2 configuration spend its GPU time? The answer is a ranked list of kernels, memory copies and CUDA API calls, measured on the real configuration. It names the next training-speed unit. Stage 2 trained at about 4,990 tok/s (Stage 1 of claude-488) and 4,583 tok/s in its last stage.

## Run

- Binary: claude-488's CUDA build `~/work/claude/c488/target-cuda/release/butterfly-v4`, unchanged.
- Arguments: Stage 2's own argv (`/proc/1907436/cmdline`, saved), with three changes: 3,276,800 pretrain tokens (100 steps of 64 × 512), 1 stage, and outputs under `~/work/claude/e2/gprof`.
- Two runs, one after the other:
  1. Plain, for tok/s without the profiler.
  2. `nsys profile --trace=cuda,osrt --sample=none`, then `nsys stats` for `cuda_gpu_kern_sum`, `cuda_api_sum` and `cuda_gpu_mem_time_sum`.
- It starts only after Stage 2's process exits. The GPU's other tenants are recorded before and after the runs (`nvidia-smi --query-compute-apps`).

## What a result means

- This is a measurement, not a training claim. No checkpoint from it is used, and no bar or milestone rests on it. It is a throughput check of an existing build: no §4.5 pre-registration.
- Output: the top kernels by total GPU time with their share, the host-device copy time, the API time, the plain-run tok/s, and the profiler's slowdown.
- Instrument limits: other tenants on the card inflate absolute times, and the shares are of this process's GPU time only.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-499/**`
- `docs/research/notebook/m4-serving.md` (one row) or the training notebook, whichever holds training-speed rows.

Cost: $0 (Wick). Branch `claude/project-thread-nn04j7`.
