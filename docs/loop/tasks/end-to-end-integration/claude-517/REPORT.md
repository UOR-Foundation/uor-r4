# REPORT: end-to-end-integration, claude-517 (workstream E, unit E15 stage 1): **the largest backward cost is the PKM key-gradient section that thread 0 runs alone: 38% of the layer-loop backward at d512 l10 and 42% at d1024 l6 on a 4090. Gradient atomics are about 1.5%.**

## What did not work, first

- **My first split put the PKM backward at 49% of the layer loop and stopped there.** That is the whole PKM section. It hid that only one of its three parts matters: the route recompute is 5.6%, the value loop 5.0%, and the key-gradient section 38.1% (d512). Fixing "the PKM" in general would have been the wrong ORDER.
- **The 5090 run of the plain counter build did not start** (`rc=127`, binary name wrong on the pod; `statusprof5.4090` shows it for P512-prof-1, P512-prof-2 and P1024-prof). The 5090 numbers below are from the atomics-removed build only, one or two runs per shape, and the 5090 has no three-way PKM split.
- **The atomics-removed 5090 d1024 run read +8.5% over main (14,575 vs 13,436 tok/s), one run, not repeated.** On the 4090 the same build gains 1.0% (d512) and 1.8% (d1024) over the plain counter build, in two runs each. I do not read the 5090 figure as a measurement of atomic cost.

## What changed

Documentation and evidence only: this ORDER, this REPORT, `NEXT-ORDER-claude-518.md`, the counter patches and run scripts in `evidence/`, a notebook row. No production code.

## Feasibility arithmetic

Shares are of the summed counters of block 0 across the run (the sections of one backward layer, all layers and steps). They include the time other threads wait at the barrier, which is what the step actually pays. They are not a share of the whole step: the coordinator's figure puts the whole backward at 68–79% of the step, and I did not re-measure that here.

The key-gradient section (`PROF_MARK(12)` in `evidence/prof2-split.patch`) is one `if (tid == 0)` block per PKM head: for each of the 4 top-k entries it divides, then loops over `pkm_key_dim` (32 at d512, 64 at d1024) doing two `atomic_add_i64` and two clamped shared-memory updates per step. 8 heads × 4 entries × 32 × 4 operations = 4,096 serial operations per layer at d512, with 255 threads idle behind a barrier.

If that section drops by 85% (an even split of its 4 × 2 × key_dim independent element updates over 256 threads, with the 4-entry chain kept in order per element), the layer-loop backward loses 32% (d512) or 35% (d1024). With the backward at 68–79% of the step that is a 22–28% shorter step, a **1.28–1.39×** speed-up. This is an upper bound: it multiplies a share of the layer-loop backward by the coordinator's share of the whole backward, and the layer loop is only part of that backward; the 85% removal is assumed, not derived; and the new barriers are not counted. The bar in `NEXT-ORDER-claude-518.md` is set well below that (1.15×) because the barriers added per head are not measured.

## Risks that could still kill the unit

None for the measurement. The counters themselves add syncs, but the counter build trains at the same speed as main (9,139 / 9,140 vs 9,144 tok/s at d512; 10,292 vs 10,287 at d1024), so the total overhead is about 0.1%. That does not bound how the time is spread across sections: the extra `__syncthreads()` at each mark removes some overlap between neighbouring sections, so individual shares carry an unmeasured error.

## Measurements

All 4090 runs: one GPU process on the card, `UOR_BFY_PAIR=0`, 1,310,720 tokens, seed 20261128, `--smoke`. Status lines: `evidence/pod4090/statusprof.4090`, `statusprof2.4090`, `evidence/pod5090/statusprof5.4090`. Sections are named as in the patches: the mark number is the slot that collects the time before that comment.

**4090, share of the layer-loop backward (sum of 13 counters; d512 107.5 Gcycles, d1024 114.7 Gcycles).**

| Section (slot) | d512 l10 | d1024 l6 |
|---|---|---|
| PKM key-gradient section, thread 0 only (12) | **38.1%** | **41.6%** |
| Shared-`b_in` ReGLU FFN backward (2) | 21.7% | 27.6% |
| Recompute before the PKM (0), the loop's forward re-run | 9.7% | 5.8% |
| Recompute `n1_mix` and attention state after the FFN (5) | 3.9% | 4.4% |
| Attention backward (4), 4 attention layers at d512, none at d1024 | 6.1% | 0.0% |
| PKM route recompute and top-k (10) | 5.6% | 6.9% |
| PKM value gradient and per-entry reductions (11) | 5.0% | 3.0% |
| Rotor/K/V/Q backward (7) | 5.3% | 7.1% |
| Shift-mix backward (8), quaternion backward (6), norm1 and norm2 adjoints (9, 3), PKM tail (1) | 4.6% | 3.6% |

Whole PKM (1, 10, 11, 12): 48.7% at d512, 51.5% at d1024. Both recompute slots (0, 5): 13.6% and 10.2%.

**Gradient atomics (plain store instead of `atomicAdd`, wrong numbers, timing only).** 4090 d512: PKM section 52.11 → 50.62 Gcycles (−2.9% of the PKM section, 1.4% of the loop); tok/s 9,227 / 9,224 against 9,139 / 9,140 (+1.0%). 4090 d1024: PKM 58.95 → 57.29 Gcycles; tok/s 10,482 against 10,292 (+1.8%). The atomics are **1–2% of the step**, not the target.

**Counter overhead.** Counter build against main, 4090: d512 9,139 / 9,140 vs 9,144 tok/s; d1024 10,292 vs 10,287.

**5090 (atomics-removed build, shares of the layer loop, d512 / d1024).** PKM whole 44.4% / 48.9%; FFN 22.7% / 27.9%; recompute (0 and 5) 15.7% / 12.4%. Same order as the 4090, so the thread-0 section is expected to dominate there as well, but its share is not measured on the 5090.

**Not isolated: register spills and local-memory traffic.** `ptxas -v` gives 1,954 bytes of spill stores and 2,404 bytes of spill loads (`evidence/ptxas-main-sm89.txt` of claude-515, PR 4600); a cycle counter cannot separate them from the arithmetic in each section, and I did not run Nsight Compute. A spill share is therefore open, not zero.

## Checks run at the head

Status lines above read from `evidence/`; `git apply --check` passes for all three patches against the kernel on this branch (main at 2772a2f69). Counter builds are not trained for quality: the numbers they print are timings.

## Compute

4090 pod `vast-64369383` ($0.869/h, 17 minutes of GPU time for this unit) and GPU 0 of the pool pod `vast-64315298` (7 minutes), both from claude-515's lease; about $0.3 added. Pods released when done.

## Skills used

None.

## Still open

- **The fix**: `NEXT-ORDER-claude-518.md` (parallel key-gradient update, bit-identical).
- The FFN backward is the second largest (22–28%) and was not split inside; it should get the same three-way counters after the PKM fix, since its largest part may be another thread-serial reduction.
- The recompute (10–14%) could be cached from the forward only by storing more per-position state; that has a memory cost that this unit did not size.
- Register spills: needs Nsight Compute on a pod or a register-capped build comparison.

## Plain summary

I put cycle counters in every section of the backward pass of one layer. The biggest single cost is not the butterflies or the atomics: it is one block of code in the PKM backward that only one thread out of 256 runs, while the other 255 wait. It is about 38–42% of the layer loop. Atomics are 1–2% of the step. The fix is in the next ORDER and can keep every result bit-identical because the same additions happen, just on different threads.
