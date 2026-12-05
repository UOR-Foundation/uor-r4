# ORDER: end-to-end-integration, claude-503 (workstream E, unit E9: occupancy of the fused v4 training kernel)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). Coordinator direction 2026-12-05T20:36Z: "E9 kernel occupancy: probe `__launch_bounds__(256,2)` … integer-only and bit-identical … fair baseline = same pod, same session, A/B." Casey 15:27Z: "we should always be optimizing our training to be faster … operation efficiency is what ultimately will get us to the model we want."

## Why

The claude-499 profile ran the Stage 2 configuration for 100 steps on an RTX 4090 (128 SMs). It found:

- `bfy_v4_batch_fwd_bwd_kernel` takes 88.8% of GPU time.
- At batch 64 the run makes 5,051 tok/s. At batch 128 it makes 10,011 tok/s, and at batch 256, 10,024 tok/s.
- ptxas `-v` on main's source (no flags beyond `-O3 -arch=sm_89`) reports 255 registers per thread, 1,312 B of stack, and 1,496 B / 1,676 B of spill stores / loads.

255 registers × 256 threads uses 65,280 of the SM's 65,536 registers, so only one block fits on each SM. Shared memory is 46,512 B per block, so two blocks fit in the 4090's 100 KB per SM, and three do not.

Static probe:

| Register cap | Spill stores / loads |
|---|---|
| none | 1,496 / 1,676 B |
| `-maxrregcount=128` (what `__launch_bounds__(256,2)` forces) | 5,194 / 8,072 B |

So two resident blocks cost about 4.8× the spill loads. Only a timed run can say which effect wins.

## Change

Add one attribute to one kernel in `docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4/src/butterfly_kernels_v4.cu`:

```
extern "C" __global__ void __launch_bounds__(256, 2) bfy_v4_batch_fwd_bwd_kernel(
```

Nothing else changes: no arithmetic, no launch configuration, and no host code. The launch already uses `threads = dim.min(256)`, so 256 is a true upper bound. A 128-thread variant is out of scope. Shared memory is sized by `dim`, not by thread count, so it would still allow at most two blocks per SM, and it would change the launch code.

## Arms and fairness

- Arm A is `origin/main` at `f933fa1a`. Arm B is A plus the attribute.
- Both are built on the same pod, with the same nvcc (12.8) and the same `cargo build --release --features cuda`.
- Both use the claude-499 argv (Stage 2 config, `--pretrain-tokens 3276800 --pretrain-stages 1`, seed 20261128).
- At batch 64, three interleaved pairs run in the order A, B, A, B, A, B. Then A and B run at batch 128 and at batch 256, also interleaved (A128, B128, A256, B256). Every comparison is on this pod, in this session.
- **tok/s definition:** 3,276,800 tokens divided by the `stage 1 DONE in <s>s` wall time. This includes the in-stage eval kernel, which is identical in both arms. The log's last `tok/s=` field is recorded as a secondary figure. Context creation, cubin load and checkpoint save fall outside the stage timer. There is no separate warm-up run, but both arms pay the same once-per-process cost.
- Before and after every run, I log `nvidia-smi --query-gpu=clocks.sm,clocks.mem,temperature.gpu,power.draw,utilization.gpu` and the compute-app list. Any co-tenant invalidates that run, and it is repeated.

FIT review (fresh-context reviewer, before the run): FIT-with-fixes. Applied here:
- 3 pairs, not 2, with a per-pair floor.
- A is re-measured at batch 128 and 256 on this pod.
- tok/s is defined, and clocks are logged.
- ptxas is read with the build.rs flags.
- Residency is checked through the batch-256 result.

## Gates

1. **Bit-identical:** at batch 64, B's final `win_loss_q15` equals A's, and both equal 1,186,737 (the claude-499 value). The `model.uorbfy04` sha256 is equal across A and B. Register allocation must not change integer results. Any difference is a FAIL, and the attribute does not ship.
2. **Speed bar:** at batch 64, every one of the 3 pair ratios B/A is at least 1.10, and their median is at least 1.15. At batch 128 and 256, B/A is reported against A measured here.
   - **Residency check:** if two blocks really are resident on each SM, B at batch 256 runs faster than B at batch 128, unlike A, which is flat from 128 to 256. If B is flat too, two blocks per SM were not achieved, whatever ptxas reports.
3. **Static record:** ptxas `-v` registers, stack and spills for both arms. These come from the pod's nvcc 12.8 with the exact build.rs flags (`-cubin -arch=sm_89 -O3 -x cu`).
4. **Negative control:** the gate can fail. Changing the seed by one in a separate run must move the final loss. This shows the loss/sha gate is sensitive and not constant.
5. No MMA, tensor-core, softmax, float or matmul is introduced. The repo's `ptx_scan` test still passes.

## Outcomes

- **Pass:** the attribute merges, and the batch-128 config note goes to the coordinator for the next Stage run (paired with an lr check).
- **Fail on speed:** the attribute is recorded as a negative (spills cost more than occupancy gains) and is not merged. The next lead is to cut live state in the kernel (split forward and backward, or move per-layer scratch to shared memory) before trying a register cap again.
- **Fail on bit-identity:** stop and classify. Register allocation should never change integer results, so a difference means a race or undefined behavior that the extra occupancy exposed. That is a finding of its own.

## Compute

Run on `vast-64285608` (RTX 4090) under the claude GPU pool lease, as the coordinator directed: 11 runs, about 100 min, under $2. The lease is released when done.

## Scope

One kernel attribute, plus the ORDER, REPORT, evidence and notebook row. No training run beyond these 100-step probes.
