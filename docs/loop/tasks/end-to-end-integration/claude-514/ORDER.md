# ORDER: end-to-end-integration, claude-514 (workstream E, unit E14 stage 2: build the block pair per sequence to the claude-513 ORDER)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md).

Coordinator, 2026-12-06T03:41:23Z:

> E14 is a go. Run step 1 now; if the measured ceiling is under 1.15x, stop and report; otherwise build to the ORDER's bars (E14-I, E14-S >=1.25x, E14-H, E14-R), PR, fresh-context review, queue via the Wick watcher, and report the stage balance at d1024 l6 as well. Negatives first.

Stage 1 (the feasibility note, the measured ceilings of 1.90× and 1.93×, the design and the bars) merged in PR 4580 as [claude-513](../claude-513/ORDER.md). This ORDER is its stage 2, the build, under a new number because the unit number claude-513 already holds a merged ORDER. It changes no bar, status or scope of any milestone.

## Bars (fixed in the claude-513 ORDER before any build, copied unchanged)

| Bar | Pass |
|---|---|
| E14-I identity | Step log, model sha256 and eval equal to main's kernel at batch 64 on d512 l10 and d1024 l6 sk64, also at batch 8 and on one SFT run. |
| E14-S speed | tok/s at batch 64 on d512 l10, same machine, 3 interleaved pairs: median ratio ≥ 1.25×. |
| E14-H harmless | The pair launches only when all pairs can be resident; at batch 256 the launch falls back to main's kernel, bit-identical and not slower. |
| E14-R robust | 20 identity runs, 5 with a second GPU process, give one sha and no hang (10-minute watchdog). |

- Three planted defects (no wait, previous-position slot, no per-role BOS filter) must each change the step log.
- E14-I failing stops the unit. E14-S missed means not merged, with the time accounted by the clock counters.

## As built

- The design is the claude-513 ORDER's: role A runs the embedding and layers [0, L/2), role B the rest, the kv read, the heads and the loss, as a wavefront over positions, with the only crossing values `s_x` (forward) and `s_dx` (backward) in global memory.
- Flags are monotone counters (`flag_f` = `t + 1`, `flag_b` = `seq_len − ti`) zeroed by a host memset before each paired launch, in place of the per-step epoch of the claude-513 ORDER, so no stale-flag case exists. Each wait is bounded at 120 s and ends the step with `E14-PAIR-TIMEOUT`.
- The pair launches only if `batch ≤ min(max_batch, SMs × blocks per SM ÷ 2)` from the occupancy API; otherwise main's kernel runs. `UOR_BFY_PAIR=0` turns the pair off.
- Planted defects are applied by `sed` on Wick, not by a switch in the code.

## Compute

Wick's RTX 4090 for identity and planted runs. Speed, fallback and robustness on a rented 4090 pod, because Wick's card is shared with another lab's jobs: about 0.6 h at $1.616/h. Reported in the REPORT.
