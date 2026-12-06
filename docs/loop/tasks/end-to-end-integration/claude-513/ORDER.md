# ORDER: end-to-end-integration, claude-513 (workstream E, unit E14: fill the GPU at batch 64 by splitting each sequence across two blocks, without changing the recipe)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md).

Coordinator, 2026-12-06T03:33Z:

> E14, fill the GPU at batch 64 without changing the recipe. The kernel runs one 256-thread block per sequence, so batch 64 uses 64 of 128 SMs. Investigate parallelism inside a sequence, integer-only, bit-identical to main (same loss, sha, step log at batch 64 on d512 l10 and d1024 l6 sk64), no MMA/tensor-core. First a one-page feasibility note, then an ORDER with a pre-registered bar (≥ 1.25× at batch 64) and a fresh-context red-team review, then build. Wick's 4090 first if free. If the feasibility note says the ceiling is under 1.15×, say so and stop.

This is not a bar, status or scope change for any milestone. This ORDER is the first of two stages: the feasibility note ([REPORT.md](REPORT.md)) and the pre-registered design below. The build is stage two and starts only after the red-team review of this ORDER.

## Design under test: a two-stage layer pipeline

Each sequence is run by a pair of blocks, `blockIdx.x = 2 s` (stage A) and `2 s + 1` (stage B).
- Stage A: embedding and layers 0 to L/2 − 1, forward and then backward.
- Stage B: layers L/2 to L − 1, the final norm, the heads, the kv read and the loss.
- Positions flow through the pair as a wavefront: A runs position t + 1 while B runs position t. The backward wavefront runs in the other direction.
- The handoff buffers are global memory (`s_x`-sized vectors, 4 × dim bytes) with a flag per position, written after `__threadfence()` and read after an acquire load. No arithmetic changes: every layer runs the same code on the same data, only on a different block.

## Bars, fixed before any build

| Bar | Pass |
|---|---|
| E14-I: identity | At batch 64 on d512 l10 (the claude-499 smoke argv) and on d1024 l6 sk64: the step log is byte-equal to main's, and the model sha256 and the eval digest are equal. Also equal at batch 8 and on one SFT step. |
| E14-S: speed | tok/s at batch 64 on d512 l10, same machine, interleaved runs of the new kernel and main's kernel, 3 pairs: median ratio ≥ 1.25×. |
| E14-H: harmless | The paired kernel launches only when all pairs can be resident (see Residency below). At batch 256 the launch falls back to main's kernel; the report shows that fallback is bit-identical and not slower. |
| E14-R: robust | 20 runs of the identity check, including 5 with a second GPU process running, give the same sha every time and no hang (a 10-minute watchdog per run). |

- E14-I is a hard gate. Any difference stops the unit.
- A planted defect must fail E14-I. The defects are deterministic, not races: (1) skip the wait entirely; (2) read the handoff slot of position t − 1; (3) drop the per-role BOS filter described below. Each must change the step log, and the report names each diagnostic. A missing fence or acquire cannot be planted reliably on one GPU, so E14-R is the defence for races.

## Pass and fail

- **Pass on all four:** merge the kernel, selected at launch when batch ≤ 128, and make the speed the new baseline for every later unit.
- **E14-S missed:** not merged. The report says where the time went, by the in-kernel clock counters from step 1 of the plan.
- **E14-I fails:** not merged, and the diagnosis goes first in the report.

## Plan

1. **Measure first.** Add clock64 counters per layer, forward and backward, in a side build of the kernel (not merged), and read the per-layer share of the step at batch 64 on Wick. The pipeline needs the two stages to cost about the same. If one stage is more than 60% of the step, move the split layer, or use a 3- or 4-stage pipeline.
2. Build the paired kernel as a role parameter of `bfy_v4_batch_fwd_bwd_kernel` itself, so every layer call site is shared with main.
3. Run the bars on Wick (free before Shannon's slot) and on a rented pod for the cross-host check. A rented pod needs no approval within the project's caps; the spend is reported.

## Compute

- Wick's RTX 4090 first. A pod only for the cross-host identity run: about 1 h of a 4090, under $1.
- All runs detached with a status file and a Wick-side watcher.

## Red-team findings, fixed here (fresh-context review of this ORDER and the kernel, before any build)

The reviewer found no dependency that kills the pipeline: per-layer state (carry, shift taps `saved_n1[l][t]`, attention rings, `dh_carry_gl`, `dshift_gl`) is indexed by layer, the kv read, heads and loss come after the last layer, and their backward comes before layer L − 1. Six gaps, each now part of the design:

1. **BOS reset crosses layers** (forward, lines 2496 to 2510). At a BOS position the block zeroes `carry_l` for all layers and resets `attn_bos` and `kv_ms`. Each role resets only its own layers' carry. Both blocks compute `attn_bos`, and `kv_ms` is stage B's. The backward BOS scan (lines 2788 to 2795, a backward search for the last BOS token) is applied by each role to its own layers. Planted defect (3) removes this filter.
2. **Start-up and end of kernel.** These run once per block today and need one writer each and a pair barrier: `out_seq_loss` = 0 (2358), kv workspace zeroing (2412 to 2417), attention workspace zeroing and header (2468 to 2481), `dh_carry` and `dshift` zeroing (2772 to 2780), and the end write-back of `shift_state` and the attention header (2455, 2492 to 2493). Each stage writes back only its own layers' state, and stage A alone writes the attention header. A pair barrier (a flag carrying the step epoch) follows each start-up step that the partner reads.
3. **Planted defects are deterministic.** See the bars.
4. **Residency.**
   - The pair needs both blocks resident. At batch 64 that is 128 blocks, under the bound of 256 (2 per SM).
   - At batch 256 it would be 512 blocks, more than can be resident, and B blocks waiting on non-resident A blocks would hang. So the paired kernel launches only when `occupancy-per-SM × SM-count ≥ grid`, checked at launch with the CUDA occupancy API, and otherwise main's kernel runs. A cooperative launch is the checked alternative if cudarc exposes it.
   - Registers and launch bounds for two blocks per SM are checked at build (`ptxas -v`) and reported. Static shared memory is 2 × 45.5 KB = 91 KB.
   - Another GPU process may take SMs. E14-R tests this, and each wait has a spin bound that aborts the step with a typed error instead of hanging.
5. **Handoff buffer.** One slot per position per pair, `seq_len × 4 × dim` bytes per direction: about 1 MB per direction per pair at d512 and seq 512, so about 128 MB over 64 pairs. No ring, so no consumed-flag. Each slot has a flag holding the step epoch, so step n + 1 never reads step n's flags.
6. **Reductions.** Gradient atomics round each term before the add (lines 2747 and 2757). The saturating `total_loss` and the `dhc` and `dhf` clamps run in stage B in main's order. The per-layer backward atomics past line 2847 were not read by the reviewer; step 1 reads them before any build.

Open from the review: the 3.6 s step time includes the optimizer and host time, so 7 ms per position is an upper bound. Step 1 measures the real per-position time.

## Stage 2 (build), 2026-12-06: as built

- Result: all four bars pass. See [REPORT.md](REPORT.md). E14-S 1.835× (bar 1.25×).
- One change to the design above. Item 2 and item 5 of the red-team list used a per-step epoch in each flag. The build uses monotone counters instead: `flag_f` = `t + 1` and `flag_b` = `seq_len − ti`, zeroed by a host memset before each paired launch, so no epoch or stale-flag case exists. Each wait is bounded at 120 s and ends the step with `E14-PAIR-TIMEOUT`.
- The residency check uses the occupancy API and the SM count: the pair launches only if `batch ≤ min(max_batch, SMs × blocks per SM ÷ 2)`. At batch 256 on a 4090 it falls back.
- The planted defects were applied by editing the kernel with `sed` on Wick, not by a switch in the merged code.
