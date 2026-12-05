# REPORT: end-to-end-integration, claude-504 (workstream E, unit E10: divide and rescale audit; first site, the Givens beta table): **PASS, 1.82× TRAINING SPEED, BIT-IDENTICAL.** The v4 CUDA trainer now looks up the Givens shear's `beta` and `dbeta/dalpha` in a table that is refreshed after every weight write, where it used to run a bit-serial divide loop for each pair. On an RTX 4090 the Stage 2 configuration went from 5,101 to 9,284 tok/s at batch 64, 1.82× in every one of 3 interleaved pairs. At batch 128 it went from 10,103 to 18,373 tok/s. The final loss and the model sha256 are equal in every pair.

## What did not work, first

- **The negative arm proved the point, but not by the planned line.**
  - Arm C is B with the post-AdamW refresh deleted. It did fail: its final window loss is 1,270,929, not 1,186,737.
  - It then stopped at the trainer's own GPU-vs-CPU eval spot-check ("Bar A CPU spot-check mismatch: 64 diffs") before the stage-end `givens_table_stale=N` line could print.
  - So gate 3's planned "C prints N > 0" was not observed. The stale table was caught by two other independent checks: the loss gate and the existing CPU cross-check ([negC/plain.log](evidence/runs/negC/plain.log)). In B every stage printed `givens_table_stale=0`.
- **ptxas shows no register relief.** The fused kernel stays at 255 registers in both arms, and its stack and spill grew slightly in B ([ptxasA](evidence/ptxasA.txt), [ptxasB](evidence/ptxasB.txt)):

  | `bfy_v4_batch_fwd_bwd_kernel` | Registers | Stack | Spill stores / loads |
  |---|---|---|---|
  | A (main) | 255 | 1,312 B | 1,496 / 1,676 B |
  | B (table) | 255 | 1,360 B | 1,528 / 1,844 B |

  The gain is therefore not from occupancy. Removing the variable-trip divide loops cut instructions and warp divergence. This is my reading: the unit has no in-kernel timer to confirm it.
- **The pairs ran beside other work.** For the batch-64 pairs 1A and 1B, GPU 1 of the same pod was running arms C and R; both were mine, and their names are in [gpu.txt](evidence/runs/p1A/gpu.txt). Pairs 2 and 3 ran with GPU 1 idle. Every pair gives the same ratio, 1.82×, so the side load did not move the result.

## What changed

- **`butterfly_kernels_v4.cu`:**
  - New `bfy_v4_givens_table_kernel`. For every flat weight index `k` it fills `beta_tab[k]` (int16, since beta is clamped to the int16 range) and `dbeta_tab[k]` (int32), calling the same `givens_beta_q15_dev` and `givens_dbeta_dalpha_q15_dev` the lifting used. It also writes a device descriptor `g_givens_tab = {weights, beta_tab, dbeta_tab, n}`.
  - `block_lifting_forward` and `block_lifting_backward` read the table at `shears − g_givens_tab.w0 + stage_base + p` instead of dividing.
  - New `bfy_v4_givens_table_check_kernel`, which counts stale entries.
  - An optional `BFY_GIVENS_TABLE_RANGE_CHECK` build traps if any shear range falls outside `[w0, w0 + n)`.
- **`cuda_backend.rs`:**
  - The two tables are allocated once, about 124 MB at 10.3 M parameters.
  - `refresh_givens_table()` runs at the end of `new()` and right after each AdamW launch, on the engine's one stream. These are the only two writers of `d_weights` in the crate.
  - New `givens_table_stale_count()`, and new `givens_table_exhaustive_check()` for gate 1.
- **`main.rs`:**
  - A `givens-table-check` subcommand for gate 1.
  - A `givens_table_stale=N` line at every stage end.
- There is no float, softmax, MMA or matmul, and no change to any other divide, rounding or launch configuration.

## Measurements

The pod was `vast-64296771` (2 × RTX 4090, nvcc 12.8, `-cubin -arch=sm_89 -O3`). The argv is claude-499's Stage 2 smoke run: 3,276,800 tokens, 1 stage, seed 20261128. tok/s = 3,276,800 / `stage 1 DONE` seconds ([run.status](evidence/run.status), [build.status](evidence/build.status), with the binary sha256s).

| Run | Arm | GPU | Stage s | tok/s (definition) | tok/s (log) | Final loss | Model sha256 |
|---|---|---|---|---|---|---|---|
| p1A | A | 0 | 623 | 5,260 | 5,100 | 1,186,737 | `79917e2c…` |
| p1B | B | 0 | 342 | 9,581 | 9,283 | 1,186,737 | `79917e2c…` |
| p2A | A | 0 | 623 | 5,260 | 5,101 | 1,186,737 | `79917e2c…` |
| p2B | B | 0 | 342 | 9,581 | 9,284 | 1,186,737 | `79917e2c…` |
| p3A | A | 0 | 623 | 5,260 | 5,101 | 1,186,737 | `79917e2c…` |
| p3B | B | 0 | 342 | 9,581 | 9,285 | 1,186,737 | `79917e2c…` |
| b128A | A | 0 | 304 | 10,779 | 10,103 | 1,408,479 | `6d415967…` |
| b128B | B | 0 | 167 | 19,622 | 18,373 | 1,408,479 | `6d415967…` |
| rangeR | R | 1 | 333 | 9,840 | 9,524 | 1,186,737 | `79917e2c…` |
| negC | C | 1 | — (aborted) | — | 9,324 | 1,270,929 | — |

- Pair ratios B/A at batch 64: 1.822, 1.822, 1.822 (median 1.82, bar ≥ 1.10, every pair ≥ 1.05). At batch 128: 1.82×.
- Batch 64 → 128 still nearly doubles throughput in both arms. So the kernel stays occupancy-bound, as claude-499 found. This change made each block faster, not more numerous.

## Checks run at the head

| Gate | Result |
|---|---|
| 1. Exhaustive equality, all 65,536 int16 alphas, GPU table vs CPU `givens_beta_q15` / `givens_dbeta_dalpha_q15` | beta 0 mismatches, dbeta 0 mismatches ([gate1.log](evidence/runs/gate1.log)) |
| 2. Bit-identical training at batch 64 | loss 1,186,737 and model `79917e2c…` in all 6 pair runs; also equal at batch 128 (`6d415967…`) |
| 3. Staleness | B: `givens_table_stale=0` in every run. C (refresh deleted): loss 1,270,929 ≠ 1,186,737, and the trainer's CPU spot-check aborts the run (see above) |
| Provenance trap (arm R, range check compiled in) | no trap; loss and sha equal to A and B |
| 4. Speed | median 1.82× at batch 64 (bar 1.10), every pair 1.82× (floor 1.05) |
| 5. ptxas | 255 registers in both arms; table kernels 0 stack, 0 spill (table above) |
| 6. No float, MMA, softmax or matmul added | the new kernels are integer loads, stores, compares and the existing device functions |

## The rest of the audit: remaining divides, roots and rescales

**CUDA trainer (`butterfly_kernels_v4.cu`).** There is no hardware `/` or `%` anywhere. Every divide is `div_u64_nodiv` / `div_u128_nodiv`, a shift-subtract loop of `clz(den) − clz(num) + 1` steps. Every root is `isqrt_*_nodiv`, bit by bit.

| Site | Divisor kind | How often | Can it be exact without the loop? |
|---|---|---|---|
| Givens beta, dbeta (lifting) | per weight, constant within a step | per pair × stage × token: the hottest site | **Done here** (table) |
| RMSNorm `(1<<40)/rms` and `isqrt_u128(mean_sq)` | per row | once per row per norm | Already hoisted to one reciprocal per row. The root could be `isqrt_u64`, see below |
| AdamW `m·lr/(isqrt(v)+eps)` | per weight, per call | once per weight per step | 0.2% of GPU time (claude-499); not worth a unit |
| Sparsemax τ, PKM weights `pos·Q15/sum_pos`, scores-to-probs `z·Q15/denom` | per call (data-dependent sum) | per candidate per token | The divisor changes per call. A reciprocal is exact only with a per-call bound proof, so these are the next candidates by call count |
| kv read and attention normalisers | per call | per read per token | as above |
| unit quaternion and stereographic gate | per call | per gate per token | as above |

**CPU and serving path (Rust).** Serving already holds the same table: `PreparedLifting::new` (`butterfly_rotor.rs:497`) and the v4 prepared int16 beta (`butterfly_rotor_v4.rs:3965`) compute `givens_beta_q15` once at load. This unit gives the CUDA trainer the equivalent. The reference and CPU-trainer lifting (`butterfly_rotor.rs:309`, `:343`, `:388`) still divides on every call. Other sites:

- RMSNorm divides per element in the forward and per element in the backward, all at i128.
- Sparsemax τ by `k*`, and `pos·Q15/sum_pos`.
- `isqrt_u64` and `isqrt_u128` are Newton loops with one divide per iteration.
- The optimizer has signed `/8`, `/16` and `/(1<<wd_shift)`. These are powers of two, but signed division truncates, so a shift is exact only with the sign-split round that the code already writes out.

The CPU trainer is not the qualifying path (§3.5).

**CRT/RNS (Casey's 21:04Z question).** CRT can carry an exact sum or product, but not the rescale-and-round, clamp, sign/ReGLU gate or compare that follow almost every product here: each of those needs the value back (base extension).

So it only helps a wide exact accumulator. There are two in the trainer:
- **RMSNorm `sum_sq`** is held in `unsigned __int128`. Its terms are bounded by `ACT_CLAMP² = 2^44`, so a 512-lane row stays below 2^53 and a 1,024-lane row (the CUDA maximum) below 2^54. This accumulator **fits in u64 exactly**. The cheaper exact change is to narrow it to u64 and `isqrt_u128` to `isqrt_u64`, not to split it into residues.
- **Gradient sums** go through `atomic_add_i64`, which is already 64-bit.

The only products above 64 bits are `x · gain · (2^40/rms)`, about 2^77. Each is a single product followed straight away by a rescale-and-round, which is exactly what RNS cannot do without reconstructing the value. **Answer: CRT would not cut these divides.** The bit-serial divides went away here through a per-step table, because the divisor depended only on weights that change once per step.

## Review

A fresh-context review at `1fc06d4e` gave APPROVE-with-nits. It traced every shear pointer to `weights`, found the only two writers of `d_weights`, and confirmed per-module descriptors and the widths. Its nits:
- N1: a non-zero stale count now fails the run instead of only printing.
- N2: gate 1 is the `givens-table-check` subcommand run on the pod ([gate1.log](evidence/runs/gate1.log)), not a CI test, because CI has no GPU.
- N3: arms C and R were derived with the one-line `sed` edits recorded in [build.sh](evidence/build.sh) and [build.status](evidence/build.status).
- N4: the shear-from-`weights` invariant is a convention, stated in the kernel comment and checkable with the range-trap build.

## Compute

- `vast-64296771`, 2 × RTX 4090 at $1.669/h, rented at Casey's 21:07Z direction so that this unit ran in parallel with claude-503 on `vast-64285608`.
- Leased 21:08Z, deleted 22:28Z: about 1.35 h, about $2.25. Evidence was copied off before `down`.

## Skills used

- `native-space-cycle` (read): the training operator changes how `beta` reaches the lifting, not what it is. The same device functions fill the table, and training and serving stay bit-identical.

## Still open

- The next divide sites by call count are the per-call normalisers: sparsemax τ, PKM `sum_pos`, scores-to-probs and the kv read. Each needs a per-call bound proof before a reciprocal can replace the loop.
- RMSNorm `sum_sq`: narrow `u128` to `u64` (proved above) and `isqrt_u128` to `isqrt_u64`.
- The kernel is still occupancy-bound at 255 registers. Batch 128 now gives 18,373 tok/s and needs the lr check noted in claude-499 before a Stage run uses it.
- The CPU trainer's lifting (`butterfly_rotor.rs:309`, `:343`, `:388`) still divides on every call. It is not the qualifying training path, but the same per-step table would apply to it.

## Plain summary

Every training step used to do thousands of slow long-division loops inside the GPU code, to turn each rotation weight into a second number. Those numbers only change when the weights change, which is once per step. Now one small extra pass computes them all into a table right after each update, and the main code looks them up. Training became 1.82 times faster, 5,101 → 9,284 tokens per second, and every result is exactly the same bit for bit. A deliberately broken copy that skips the table refresh gets a different answer, which shows the checks would catch a mistake. On Casey's question: the Chinese remainder theorem would not help here, because almost every number is rounded right after it is made, and residues cannot round.
