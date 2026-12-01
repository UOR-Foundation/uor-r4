# Kernel unit: the scan rewrite, and why it was cancelled

22 November 2026. Status: negative, cancelled by its own condition. Recorded because the answer is
worth having.

## The unit

Target: `≤100 ms/step` at batch 24, from 253 ms (micro-batch six) / 416 ms (as probed). Cancel if the
scan and vectorization together give less than 1.5×. Exact-order only: no reordering, no regrouping of
the quaternion products, so the CPU twin and the served state stay bit-identical.

## What was tried

1. `quaternion_scan_fwd` / `quaternion_scan_bwd`: walk pointers instead of recomputing a 64-bit index
   per step, and `#pragma unroll 4` so the two independent input loads issue ahead of the dependent
   state chain.
2. The f32 `ld4_act` / `st4_act`: one 128-bit `float4` load/store instead of four scalar accesses.
3. `UOR_NVCC_ARCH=compute_89` instead of `compute_80`.

## What happened

| variant | step | bits at step 40 | nearest |
|---|---|---|---|
| pristine | 417.3 ms | 10.1760 | 29 |
| pointers + unroll, vectorized access | 415.5 ms | 10.2301 | 37 |
| pointers + unroll, scalar access | 417.6 ms | 10.2301 | 37 |
| pristine rebuilt (control) | 417.3 ms | 10.1760 | 29 |

**Speed: 1.00×.** The scan is not where the time is at this batch size. Its six layers are ~24 ms of a
416 ms step; restructuring 6 % of the step cannot move it, and it did not.

**Parity: broken.** The unrolled build diverges from the pristine one — same arithmetic, different
last bits, then a different trajectory by step 40. `#pragma unroll` changes how nvcc contracts
multiplies into FMAs, and FMA contraction is not FP-order-preserving. A rebuild of the untouched
source reproduces `10.1760` exactly, so the divergence is the rewrite, not the run.

**Arch:** `compute_89` PTX was bit-identical to `compute_80` here and no faster. It also forces
`cudarc` and `candle-kernels` to rebuild, which needs `CUDA_HOME`, `CUDARC_CUDA_VERSION` and `NVCC`
set; worth knowing for any future CUDA build on this machine.

The change is reverted. `cuda_stack.cu` is byte-identical to `c577fce92ab96579`.

## What the profile says to attack instead

At the 253 ms floor: **backward 144**, forward 57, objective 20, untimed ~30. And 220 ms of the
as-probed step was outside every named stage — that is host work and allocator pressure, recovered by
`--micro-batch 6` (416 → 291 ms), which changes gradient accumulation order and therefore also needs a
parity decision before it can be the default.

So the two real levers are the backward pass and the host gap, and both are bit-parity questions
before they are kernel questions. A speed unit that ignores that will keep measuring 1.0×.

## What this does not say

It does not say the geometric kernels are well written. They are not: one thread per lane walking 512
dependent steps, 1,536 threads on a card that holds 262,144, and elementwise kernels doing four scalar
accesses per thread. It says those defects are **not** the measured bottleneck at this size; the
backward and the host orchestration are.

## Reproduce

```bash
CUDA_HOME=/usr/local/cuda CUDARC_CUDA_VERSION=13010 NVCC=/usr/local/cuda/bin/nvcc \
  cargo build --release --locked -p uor-r4-float-train --features cuda --bin train-in-space
```

Then the 40-step profile from `PROFILE-speed-2026-11-22.md`, comparing `bits` and `nearest` at step 40
against `10.1760 / 29` for the pristine source. Any kernel change must reproduce those two numbers.
