# ORDER (proposed, to be filed by the builder as `claude-518/ORDER.md`): end-to-end-integration, claude-518 (workstream E, unit E15 stage 2: run the PKM key-gradient section on all threads, bit-identical)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). Evidence: [claude-517 REPORT](REPORT.md).

This unit changes no bar, status or scope of any milestone. It makes the trainer faster with identical results; it is not a model change.

## Why

In the backward of one layer, the largest section is the `if (tid == 0U)` block after `PROF_MARK(11)` in `bfy_v4_batch_fwd_bwd_kernel` (`butterfly_kernels_v4.cu`, the PKM backward, once per head): 38.1% of the layer-loop backward at d512 l10 and 41.6% at d1024 l6 on a 4090 (claude-517 REPORT, Measurements). One thread does, per head and per top-k entry, a 64-bit divide, then `pkm_key_dim` (32 / 64) iterations of two `atomic_add_i64` and two clamped shared-memory updates, while the other 255 threads wait.

## The change

Replace the thread-0 block, per head, by three steps, keeping every arithmetic expression as it is:

1. `tid < PKM_TOP_K` (four threads): each computes `sum_w_dw` (the same four-term sum, redundantly) and its own entry's `d_sc`, with the same `div_s64_pos_nodiv` and clamp, into a new 4-entry shared array; an entry with `s_pkm_raw[idx] <= 0` is marked skipped (a flag, not `d_sc = 0`, so a skipped entry does nothing at all, as now). `__syncthreads()`.
2. The gradient atomics: all threads, flattened over (entry, half, j) = 4 × 2 × `pkm_key_dim` items strided by `bdim`; each does the one `atomic_add_i64` the loop did. The adds are exact integers, so their order does not change the sum.
3. The `s_buf2` updates: threads strided by `bdim` over `r < 2 × pkm_key_dim` (64 at d512, 128 at d1024; the stride keeps other shapes from skipping elements) each own one element and apply the four entries (elements `r >= pkm_key_dim` use `kb_base + r - pkm_key_dim`) **in order 0, 1, 2, 3**, skipping flagged entries, with the same `clamp_act(... + round_shift_q15(...))` expression. This order is the only thing that must be preserved: the clamp makes the chain non-associative. Steps 2 and 3 touch different buffers (`grads` against `s_buf2`) and need no barrier between them; one `__syncthreads()` closes the head as today.

Nothing else changes: the route recompute, the value loop and every other section stay as they are. No new dependency, no float.

## Bars (set before the build)

- **G1 identical.** Model sha, step-log sha and eval equal to main at d512 l10 sk32 batch 64 and d1024 l6 sk64 batch 64, each with the pair path on and with `UOR_BFY_PAIR=0`, plus the configurations claude-514 used for its equality claim (its REPORT, Checks run at the head). A run that did not execute does not count.
- **G2 speed.** One clean 4090, three interleaved pairs of main against the change, 1,310,720 tokens: **at least 1.15×** at d512 l10 batch 64 and at d1024 l6 sk64 batch 64, measured with `UOR_BFY_PAIR=0` and again with the pair path on. The predicted range 1.28–1.39× (REPORT, Feasibility arithmetic) is an upper bound; the bar is lower because the barrier cost of the new steps is not measured. A result below 1.15× is written as a negative, with the new counters.
- **G3 the gate can fail.** Plant two defects that change values on every run and show G1 reports a different sha for each: (a) in step 2 use `(j + 1) % pkm_key_dim` as the key-row element (stays inside the row, so it mismatches instead of faulting), (b) in step 3 swap the `ka` and `kb` halves of `s_buf2`. Two further cases only when the run proves they bite: dropping the skip flag (the run must log a count of entries with `s_pkm_raw <= 0` greater than zero; step 1 must compute `d_sc` for skipped entries too so that the defect has an effect), and reversing the entry order (3, 2, 1, 0) on inputs built to saturate `ACT_CLAMP` partway through the chain, because without saturation integer addition is associative and the order cannot change the sha. If those cannot be reached from a training run, the unit adds a device test of the 4-entry clamped chain and of the skip rule before it claims identity.
- **G4 resources.** `ptxas -v` on sm_89 (and sm_120): registers stay at 255, spill stores do not exceed 2,150 bytes (today 1,954), static shared memory grows by at most 64 bytes (today 46,528, limit 49,152).
- **G5 where the speed came from.** Rebuild the claude-517 counters on the change; the key-gradient section (slot 12) must fall by at least 70%, else the speed-up is from something else and the REPORT says so.

## Method

One builder in its own worktree; delivery through the full path (PR, fresh-context review of the exact head, merge queue, verify on fresh main). Measurements on a rented 4090 or Wick when the card is clean.

## Compute

One 4090 for about an hour (about $1).
