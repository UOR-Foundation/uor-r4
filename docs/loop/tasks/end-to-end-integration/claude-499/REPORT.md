# REPORT: end-to-end-integration, claude-499 (workstream E, unit E4: per-kernel GPU training profile of the Stage 2 configuration): **ONE FUSED KERNEL IS 88.8% OF GPU TIME, AND IT IS OCCUPANCY-BOUND.** On an RTX 4090 the Stage 2 configuration trains at 5,051 tok/s at batch 64. Batch 128 gives 10,011 (1.98×), and batch 256 gives 10,024 (flat). The kernel uses 255 registers per thread × 256 threads, which allows one block per SM. Batch 64 fills 64 of the 128 SMs, and nothing past 128 blocks can run concurrently.

## What did not work, first

- **The per-kernel ranking cannot name a hotspot inside the step.** The whole forward and backward pass is one kernel, `bfy_v4_batch_fwd_bwd_kernel`: 97 instances, 6.46 s each, 88.8% of GPU time. A finer split needs in-kernel timing (clock64 sections or Nsight Compute), not nsys.
- **The Wick nsys run failed.** It printed "Failed to write CUDA config file" (exit 1): nsys used the quota-limited `/tmp` because I did not set `TMPDIR` for it. Class: instrument (my command). The Wick plain run still worked as a cross-check ([wick-gprof-status-and-script.txt](evidence/wick-gprof-status-and-script.txt)).
- **Two first launches on the pod did nothing.**
  - The script never arrived, because `uor-pod ssh` passed no stdin.
  - Then the image had no `/usr/bin/time` and no `nsys`.
  - Fixed by shipping the script in base64, using the bash `time` builtin, and installing `nsight-systems-2025.1.3` from NVIDIA's apt repository, which the image already configures.
- **Batch 128 is not a free switch for training.** At equal tokens the final window loss is 1,408,479 at batch 128 against 1,186,737 at batch 64, because batch 128 takes half the optimizer steps. Using it needs an lr check first. This was sent to the coordinator as a config note.

## What changed

No code. This unit adds this folder's ORDER, REPORT and evidence, plus one notebook row.

## Measurements

The pod (RTX 4090, driver 580.95.05) and Wick (RTX 4090) run the same binary (sha256 `c995ad6d…`) with the same argv ([argv.txt](evidence/argv.txt)).

| Run | Steps | Stage wall | tok/s (log) | Final window loss |
|---|---|---|---|---|
| Pod, batch 64, plain | 97 | 629 s | 5,051 | 1,186,737 |
| Wick, batch 64, plain (card free) | 97 | 642 s | 4,950 | 1,186,737 |
| Pod, batch 128, plain | 47 | 307 s | 10,011 | 1,408,479 |
| Pod, batch 256, plain | 22 | 287 s | 10,024 | 1,644,082 |

The two hosts reach the same loss on the same run: integer training is deterministic across machines ([pod-plain-and-batch-scan.txt](evidence/pod-plain-and-batch-scan.txt), [wick-plain.txt](evidence/wick-plain.txt)).

nsys on the pod, batch 64, 100 steps ([kernels](evidence/stats_cuda_gpu_kern_sum.csv), [API](evidence/stats_cuda_api_sum.csv), [memory](evidence/stats_cuda_gpu_mem_time_sum.csv)):

| Kernel | Share of GPU time | Instances | Average |
|---|---|---|---|
| `bfy_v4_batch_fwd_bwd_kernel` | 88.8% | 97 | 6.46 s |
| `bfy_v4_eval_records_kernel` | 11.0% | 6 | 12.9 s |
| `bfy_v4_adamw_update_kernel` | 0.2% | 97 | 17.4 ms |

- Memory: device-to-host copies total 7.32 s over 245 copies, host-to-device 12 ms, and memset 34 ms.
- API: `cuMemcpyDtoHAsync` is 99.7% of API time. That is the host blocking on the copy that follows each kernel, not copy cost.

ptxas `-v` on main's kernel source (sha256 `ae12413e…`), with nvcc 13.1 and build.rs flags `-cubin -arch=sm_89 -O3` ([ptxas-wick.txt](evidence/ptxas-wick.txt)):

| `bfy_v4_batch_fwd_bwd_kernel` | Registers | Stack | Spill stores / loads |
|---|---|---|---|
| no cap (shipped) | 255 | 1,312 B | 1,496 / 1,676 B |
| `-maxrregcount=128` | 128 | 2,224 B | 5,194 / 8,072 B |
| `-maxrregcount=96` | 96 | 2,352 B | 5,686 / 9,692 B |

- Shared memory is 46,512 B per block, so two blocks fit in the 4090's 100 KB per SM and three do not.
- The launch is `grid = batch`, `block = dim.min(256)` = 256 (`cuda_backend.rs`).

## Checks run at the head

- Both plain batch-64 runs end at the identical window loss 1,186,737: cross-host determinism.
- The co-tenant lists before and after the pod runs are empty ([pod-co-tenants.txt](evidence/pod-co-tenants.txt)). On Wick the card showed 4 MiB used and 0% utilization before the run.
- All three `nsys stats` reports completed (`stats exit 0`, [pod-status.txt](evidence/pod-status.txt)).

## Skills used

- `native-space-cycle` (read): a measurement of the existing native integer trainer. No state, operator or artifact changed.

## Still open

- **Next unit (claude-503, E9):** `__launch_bounds__(256,2)`, so that two blocks fit per SM, against the extra spill. It is pre-registered with a bit-identity gate.
- If E9 loses to spill, the next step is to cut the kernel's live state: split forward and backward, or move per-layer scratch to shared memory. More than one block per sequence would also fill the GPU at small batch.
- The eval kernel is 11% of this 100-step run because the smoke schedule evaluates often. In Stage runs its share depends on the eval cadence.

## Plain summary

Training this model on a gaming GPU spends almost all its time in one big piece of GPU code. That code uses so much fast on-chip memory per worker that only one group of workers fits on each of the GPU's 128 compute units. At the usual batch of 64 sequences, half the GPU sits idle. Doubling the batch doubles the speed, from 5,051 to 10,011 tokens per second. Doubling it again does nothing. The next step is to make the code use less of that memory, so more workers fit.
