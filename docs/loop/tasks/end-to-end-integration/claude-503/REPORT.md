# REPORT: end-to-end-integration, claude-503 (workstream E, unit E9: occupancy of the fused v4 training kernel): **FAIL ON THE PRE-REGISTERED SPEED BAR, NOT MERGED.** `__launch_bounds__(256, 2)` on `bfy_v4_batch_fwd_bwd_kernel` is bit-identical. At batch 64 it is 0.97× in all 3 pairs, against a bar of ≥ 1.10. Two blocks per SM are really resident: at batch 256 it runs at 1.38× main, and its batch-256 run is faster than its batch-128 run. The extra spill costs more than the occupancy gains, except when the batch fills 256 blocks.

## What did not work, first

- **The batch-64 bar could not be met by design.** That is my ORDER's flaw, found after pair 1. The launch is one block per sequence, so batch 64 starts 64 blocks on the 4090's 128 SMs. Half the SMs are idle at one block each, so a second block per SM has nothing to add. Occupancy can only pay once there are more than 128 blocks. I kept the pre-registered runs and bar unchanged and report the miss.
- **Batch 64 and 128 are slower: 0.97× in every pair.** Capping at 128 registers more than quadruples the spill (table below). Each block runs slower, and below 256 blocks nothing makes up for it.
- **ptxas did not record the register line.** My `grep -A2` kept the stack and spill lines and dropped the "Used N registers" line. The cap of 128 follows from the attribute (65,536 registers / (2 blocks × 256 threads)). The batch-256 result confirms two-block residency directly.

## What changed

- No code merges. The probe was a single attribute, `extern "C" __global__ void __launch_bounds__(256, 2) bfy_v4_batch_fwd_bwd_kernel(`, on main `f933fa1a`. Arm B's build script records it ([build.sh](evidence/build.sh)).
- This unit adds its ORDER, REPORT and evidence, plus one notebook row.

## Measurements

The pod was `vast-64285608` (RTX 4090, nvcc 12.8) under the claude GPU pool lease. The argv is claude-499's Stage 2 smoke run, seed 20261128. tok/s = 3,276,800 / `stage 1 DONE` seconds ([run.status](evidence/run.status)).

| Run | Arm | Batch | Stage s | tok/s | Final loss | Model sha256 |
|---|---|---|---|---|---|---|
| p1A / p1B | A / B | 64 | 630 / 652 | 5,201 / 5,026 | 1,186,737 both | `79917e2c…` both |
| p2A / p2B | A / B | 64 | 630 / 651 | 5,201 / 5,034 | 1,186,737 both | `79917e2c…` both |
| p3A / p3B | A / B | 64 | 630 / 652 | 5,201 / 5,026 | 1,186,737 both | `79917e2c…` both |
| b128A / b128B | A / B | 128 | 308 / 319 | 10,639 / 10,272 | 1,408,479 both | `6d415967…` both |
| b256A / b256B | A / B | 256 | 288 / 208 | 11,378 / 15,754 | 1,644,082 both | `c9723d10…` both |
| negA (seed + 1) | A | 64 | 623 | 5,260 | 1,179,386 | `79a0c355…` |

- Pair ratios B/A at batch 64: 0.966, 0.968, 0.966 (bar: every pair ≥ 1.10, median ≥ 1.15). At batch 128: 0.966×. At batch 256: **1.385×**.
- **Residency check:** A is flat from batch 128 to 256 (308 → 288 s), while B speeds up 1.53× (319 → 208 s). Two blocks per SM were achieved.

ptxas `-v` with the build.rs flags ([ptxasA](evidence/ptxasA.txt), [ptxasB](evidence/ptxasB.txt)):

| `bfy_v4_batch_fwd_bwd_kernel` | Registers | Stack | Spill stores / loads |
|---|---|---|---|
| A (main) | 255 | 1,312 B | 1,496 / 1,676 B |
| B (`__launch_bounds__(256,2)`) | 128 (cap) | 2,208 B | 5,150 / 8,028 B |

## Checks run at the head

- **Bit-identity:** loss and model sha256 are equal in every A/B pair at batches 64, 128 and 256.
- **Negative control:** seed + 1 moves the loss to 1,179,386 and the sha to `79a0c355…`, so the loss/sha gate is sensitive.
- The co-tenant lists before and after each run show only this run's process ([runs/*/gpu.txt](evidence/runs/)).
- No float, MMA, softmax or matmul: the attribute changes register allocation only.

## Compute

`vast-64285608` under the claude pool lease from 20:39Z to 22:31Z: about 1.9 h at $0.893/h, about $1.70. My working folders were removed afterwards, and the pool's card was left idle for the other leads.

## Skills used

- `native-space-cycle` (read): a register-allocation probe that leaves the integer operator unchanged. Training stays bit-identical (shown above).

## Still open

- **Batch 256 is a conditional positive** (1.38×). Two things are needed before it can ship:
  - Stage runs at batch ≥ 256, which needs the lr check noted in claude-499 because larger batches take fewer optimizer steps.
  - A re-measurement on top of claude-504's Givens table (merged in the same PR). That change made each block 1.82× faster without changing registers, so the spill trade may now come out differently.
- The real lever is still fewer live registers in the fused kernel: split forward from backward, or move per-layer scratch to shared memory. Either would let two blocks fit without spilling.
- More than one block per sequence would fill the GPU at batch 64.

## Plain summary

I told the GPU compiler to fit two groups of workers on each compute unit instead of one. To do that, each worker had to give up half its fast memory and spill the rest to slow memory. At our normal batch of 64 sequences, half the compute units were idle anyway, so the extra room did nothing and the spilling made training 3% slower. At a batch of 256, enough to fill every slot twice, it was 38% faster. The results were bit for bit the same either way. I'm not merging it now, because it only pays at a batch size we don't train at yet.
