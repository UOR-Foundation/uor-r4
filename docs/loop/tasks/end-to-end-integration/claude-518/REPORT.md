# REPORT: end-to-end-integration, claude-518 (workstream E, unit E15 stage 2): **the PKM key-gradient section now runs on all 256 threads: 1.27× to 1.48× on a clean 4090, model, step log and eval bit-identical to main. The entry-order reversal never changed a training result, so a device test on saturating inputs was added: it passes on the real code and catches the reversed order.**

## What did not work, first

- **G3's entry-order reversal never bites in a training run, at either shape I tried.** Reversing the four entries in step 3 (defect D) gives the same model sha as the correct kernel at d512 l10 batch 64 (`b54e0ce51e0c9627`) and at 2 sub-keys (`5815eb7c21a89ff3`), because the clamp only makes the chain order-dependent when an intermediate value reaches it, and no training run does. Under the ORDER this made a device test required; it is written and passes (G6 below, added after the first review at the coordinator's request).
- **G3's skip-flag drop also does not bite at the normal shape.** Defect C (no skip) gives `b54e0ce51e0c9627` at d512 l10 batch 64: no entry has `raw <= 0` there. I found a shape where it does: `--pkm-sub-keys 2` (top-k must take non-positive entries). At that shape main and the change are equal (`5815eb7c21a89ff3`) and defect C gives `df1ff07047194fdc`, so the skip rule is pinned at 2 sub-keys, not at the shapes in the bars.
- **No 5090 measurement.** No 5090 pod was mine; vast-64344753 (2 × 5090) was up on another session's lease and I did not touch it. The change is not timed or built-checked beyond `ptxas` for sm_120.
- **G2 deviates from the ORDER in two ways.** I used 655,360 tokens (the identity shape), not 1,310,720. Pair-path-on has one pair of runs per shape, not three; pair-off has three interleaved pairs per shape.
- **The 68–79% backward share of the step (coordinator's figure) is still not measured here**, so the 1.28–1.39× prediction in claude-517 stayed an upper bound; the measured 1.30× (d512) and 1.45× (d1024) lie inside it.

## What changed

One change in `bfy_v4_batch_fwd_bwd_kernel` (`butterfly_kernels_v4.cu`): the `if (tid == 0U)` block after `PROF_MARK(11)` is replaced, per head, by three steps with every arithmetic expression kept:

1. `tid < PKM_TOP_K` threads compute each entry's `d_sc` (same four-term `sum_w_dw`, same `div_s64_pos_nodiv`, same clamp) into a new 4-entry `__shared__ int64_t s_pkm_dsc`; `__syncthreads()`.
2. All threads, strided over (entry, half, j), do the one `atomic_add_i64` the loop did, skipping entries with `s_pkm_raw[idx] <= 0`. The adds are exact integers, so their order does not change the sum.
3. Threads strided over `r < 2 × pkm_key_dim` each own one `s_buf2` element and apply entries 0, 1, 2, 3 in order with the same `clamp_act(acc + round_shift_q15(...))` expression, skipping `raw <= 0` entries. The closing `__syncthreads()` stays.

Static shared memory grows by 32 bytes (the `s_pkm_dsc` array). No new dependency, no float, no softmax or matmul. Also in this PR: this ORDER, this REPORT, the evidence folder, one notebook row.

## Feasibility arithmetic

From claude-517: the section was 38.1% (d512) and 41.6% (d1024) of the layer-loop backward. The counters now say it fell to 2.8% and 1.9% of a loop that is itself shorter (G5 below). The step-time gain that follows from the counters: loop total 107.5 → 68.8 Gcycles at d512 (−36%), 114.7 → 68.7 at d1024 (−40%). The measured tok/s gain is smaller than the loop gain would give if the loop were the whole step, which is what the rest of the step (forward, optimizer, data) predicts.

## Risks that could still kill the unit

- **Order and skip rule under saturation** are now pinned by the device test in `evidence/devtest/`, which extracts the step text from the kernel at build time. It tests the step 2 and 3 text, not the whole kernel; the training-run identity above covers the rest.
- **The skip rule is pinned only at 2 sub-keys.** Both runs are in `evidence/wick/status.sk2`; the 2-sub-key shape is not a quality-relevant configuration, only a test shape.
- **Co-resident pairs and the new barriers.** Step 1 adds a `__syncthreads()` per head. It is inside the same block-wide path as before, so the paired kernel's global-memory handoff is unchanged; pair-on identity runs are equal on the pod and on Wick (below).
- **Spills not isolated.** `ptxas` spill stores are 1,950 B (main 1,954 B); the effect of spill traffic on the speed-up is not separated.

## Measurements

All speed runs: one clean RTX 4090 (pod `vast-64377773`, nothing else on the card; `nvidia-smi` before each run in the run folders on the pod, status lines in `evidence/pod4090/status518`), 655,360 tokens, seed 20261128. "off" is `UOR_BFY_PAIR=0` (main's kernel path for the batch).

**G1 identical.** In every run on the pod the model sha and step-log hash are equal between main and the change:

| Shape | Model sha | Step-log hash |
|---|---|---|
| d512 l10 sk32 batch 64 | `b54e0ce51e0c9627` | `8002d607e4bebbbf` |
| d1024 l6 sk64 batch 64 | `f4e20fb83406a9a4` | `5331d0dcdc7dbbf1` |
| d1024 l6 sk16 batch 64 | `5bff0a660382f17a` | `4b037241eec3cb20` |

Each shape has pair-off (3 pairs) and pair-on (1 pair) runs; all 24 runs equal. claude-514's other configs, run on Wick with main-pair, change-pair and change-off arms (`evidence/wick/status.ident518`): d512 batch 8 (65,536 tokens, 55 steps) `bab0de21d4c87b07` equal in all three arms; d512 batch 8 with 32,768 pretrain + 65,536 SFT tokens (62 steps) `fa02af819c5eca17` equal in all three arms. Both shas are the values claude-514 recorded. The G5 counter build also reproduces `b54e0ce5…` and `f4e20fb8…`. 2 sub-keys (`evidence/wick/status.sk2`): main `5815eb7c21a89ff3`, change `5815eb7c21a89ff3`.

**G2 speed (pod, tok/s, interleaved pairs).**

| Shape | Arm | Main | Change | Ratio |
|---|---|---|---|---|
| d512 l10 sk32 | off ×3 | 8,774 / 8,758 / 8,757 | 11,357 / 11,365 / 11,344 | **1.30×** (1.294 / 1.298 / 1.295) |
| d512 l10 sk32 | pair on | 16,048 | 20,407 | 1.27× |
| d1024 l6 sk64 | off ×3 | 9,963 / 9,961 / 9,961 | 14,431 / 14,429 / 14,432 | **1.449×** |
| d1024 l6 sk64 | pair on | 18,900 | 26,731 | 1.414× |
| d1024 l6 sk16 | off ×3 | 10,496 / 10,539 / 10,503 | 15,588 / 15,596 / 15,600 | **1.48×** |
| d1024 l6 sk16 | pair on | 19,906 | 28,840 | 1.449× |

The bar was 1.15× at d512 l10 and d1024 l6 sk64, off and on: **met in both**. The spread within a shape is 0.1% to 0.4%. The Wick runs of these shapes (shared with another lab's job) show the same direction but are not clean.

**G3 planted defects (d512 l10 batch 64, pair off; reference `b54e0ce51e0c9627`).**

| Defect | Model sha | Bites? |
|---|---|---|
| A: step 2 writes `grads[… + (j + 1) % pkm_key_dim]` | `993a3cdae4683986` | yes |
| B: step 3 uses the `ka`/`kb` weight bases swapped | `8277ede8b148c2de` | yes |
| C: skip flag dropped | `b54e0ce51e0c9627` | **no** at this shape; yes at 2 sub-keys (`df1ff07047194fdc` against `5815eb7c21a89ff3`) |
| D: entry order 3, 2, 1, 0 | `b54e0ce51e0c9627` | **no** here, and no at 2 sub-keys (`5815eb7c21a89ff3`) |

The patches are in `evidence/patches/` (`defectA` to `defectD`, each applies to the changed kernel). The nonzero count of elements where the reversed chain differs, which the ORDER asked for case D, was not logged: the run showed no sha change, so a count would be zero by construction.

**G4 resources (`ptxas -v`, `evidence/ptxas-*.txt`).** sm_89: main 255 registers, 1,954 B spill stores, 2,404 B spill loads, 46,528 B static shared; change 255 registers, 1,950 B / 2,404 B, 46,560 B (+32 B). sm_120: main 1,044 B / 2,232 B, change 1,040 B / 2,216 B, 255 registers both. All within the bar (spill stores ≤ 2,150 B; shared +≤ 64 B).

**G6 device test, clamped chain (`evidence/devtest/`, Wick RTX 4090).** `run.sh` extracts steps 2 and 3 verbatim from the kernel, builds three binaries (real text; entry order 3,2,1,0 planted; skip rule dropped planted) and compares each, element by element, with a CPU reference and with a device transcription of the old thread-0 loop. Inputs saturate the chain: `int16` weights (the kernel's real type), `d_sc` and the starting `s_buf2` are drawn near the clamp, entries with `raw <= 0` occur, 3 key dims (32, 64, 5) x 3 block sizes (256, 64, 33) x 8 repeats = 72 cases, 4,848 `s_buf2` elements. Result (`evidence/devtest/result.txt`): **real text 0 mismatches in `s_buf2` and in `grads`**; the CPU forward and reversed chains differ in 1,872 elements, so the inputs discriminate; **reversed order: 1,872 `s_buf2` mismatches**; **skip dropped: 2,929 `s_buf2` and 5,509 `grads` mismatches**; the old-loop transcription equals the CPU reference (0). **Negative gate on the test itself** (`evidence/devtest/negative/negative-gate.txt`): three planted defects in the old-loop transcription (grad rounding term removed, clamp removed, rounding shift replaced) each make `run.sh` print `DEVTEST FAIL` (3,095, 1,127 and 1,294 old-loop-vs-CPU mismatches). Not covered: step 1 (the `d_sc` computation, one thread per entry) is covered only by the training-run identity, because the test feeds `d_sc` in directly. Verdict `DEVTEST PASS`.

**G5 where the speed came from (counter build `prof2n` on the change, `UOR_BFY_PAIR=0`, 655,360 tokens, `evidence/pod4090/statusg5`).** Slot 12 (the key-gradient section), cumulative cycles of block 0:

| Shape | Main (claude-517) | Change | Fall | Loop total, main → change |
|---|---|---|---|---|
| d512 l10 | 40.98 G | 1.94 G | **−95.3%** | 107.5 G → 68.8 G |
| d1024 l6 sk64 | 47.75 G | 1.30 G | **−97.3%** | 114.7 G → 68.7 G |

The bar was a fall of at least 70%: met. The other twelve slots are unchanged (d512: 66.5 G on main, 66.8 G on the change). The counter build gives the same model shas as the plain build (`b54e0ce5…`, `f4e20fb8…`), at 11,314 and 14,401 tok/s.

## Checks run at the head

- The runs above, all read from files in `evidence/`.
- `git apply --check` passes for the five patches in `evidence/patches/` against the kernel on this branch.
- Device test `evidence/devtest/run.sh` on Wick: `DEVTEST PASS` (G6).
- I did not run `cargo test` for the host crate: the change is CUDA kernel code only and the training runs exercise it. The trainer's own test run is owed to the queue's CI.
- No float, MMA, softmax or matmul was added; the new code is integer loads, stores, `atomic_add_i64` and shifts.

## Compute

Rented 4090 pod `vast-64377773` ($0.87/h), about 1.5 h including the runs of this unit (speed 40 min, planted defects, counters); about $1.3 (estimated from the hourly rate). Released and deleted. Wick (Casey's RTX 4090, shared with another lab): builds, the identity configs, defects C and D and the 2-sub-key runs, no cost. Wick `~/work/claude/c515w` removed after merge; `c508` kept.

## Skills used

None.

## Still open

- **The device test runs by hand** (`evidence/devtest/run.sh KERNEL.cu`, needs nvcc and a GPU); it is not yet a CI job. Wiring it into the queue's CI is a follow-up.
- **5090 measurement of the change** (only `ptxas` sm_120 is checked).
- **The FFN backward** is now the largest section left (34% at d512 and 46% at d1024 of the new loop total, slot 2 in `statusg5`); it should get the three-way counters next, since its biggest part may be another thread-serial reduction.
- **claude-505 / bet 3 batch 170**: the pair path falls back there on a 4090. The 64 + 64 + 42 split is the next stage, only if bet 3 still uses batch 170.

## Plain summary

One block of code in the backward pass of the PKM layer used to run on one thread out of 256 while the other 255 waited. I split its work over all threads, keeping every addition and the order of the four clamped updates, so the trained model is the same file: the same hash on all 24 speed runs and on three more configurations. A card that was not shared trains 27% to 48% faster, and the cycle counter for that block falls 95%. A planned check could not be made to fail with training runs (reordering the four updates changes nothing unless a value saturates), so I wrote a small device test with saturating inputs; it passes on the real code and fails when the order is reversed or the skip rule is dropped.
