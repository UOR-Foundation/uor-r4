# ORDER: end-to-end-integration, claude-478 (one blind M2 read of claude-477's `s5000` on a newly drawn sealed panel; no training)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-477](../claude-477/REPORT.md) and [claude-476](../claude-476/REPORT.md).

## Owner approval

Casey (owner) sent this in the [claude] top session's chat at `2026-12-03T08:23:29Z` (transcript timestamp), as one pasted block. Quoted verbatim:

> Draw the blind panel on `claude-477` `s5000` (`claude-478`, $0, no training) once #4432 merges.
> Even at 72/128 dev, this is our first unfrozen `v2` checkpoint with `TRUNK_ACK_SHORTCUT_GONE = true` (0/84 ablated imperative acks vs. `claude-468`'s 64/84), home at 127/128, and a clean climbing curve (`46 → 64 → 72`, `role_swapped` `124 → 63 → 41`). Worth spending one blind read to see if removing the 55-row `"Noted."` failure clears ≥ 52/128 blind.
> Same rules as `claude-476`:
>
> 1. Draw one fresh sealed blind panel (0 overlap against `v1`/`v2`/`v2-noack`/`v3`, `m2-fresh256`, and all prior sealed panels).
> 2. Score `claude-477` `s5000`, its `ablated` copy, and `nokv` on Wick + M1 parity/speed check.
> 3. Report the verdict and per-wording breakdown (after the verdict) and stop—no variant or retraining.

[claude]'s reading:
- One correction for the record: claude-477's committed `verdict.json` gives `s2000` **4** pairs, not 46 (the curve is 4 → 64 → 72). It does not change the release.
- "0 overlap" is enforced as in claude-476: `check.sh` refuses, fail-closed, any value word or wording found in `gate0f_data.rs`, the v1, v2, v2-noack or v3 training file, the `m2-fresh256` generator, the historical curricula, claude-451's drawn sets, and claude-469's, claude-473's and claude-476's sealed literals; the generator adds exact, n-gram and edit-distance checks.
- The M2 bar is claude-476's: ≥ 52/128 pairs, `role_swapped` ≤ complete/4, `no_memory` 0, ablated and `nokv` 0 pairs and 0 complete. A pass is reported with an M2 decision card for the owner.
- Sequencing: no GPU work and no draw before #4432 has merged.

## What [claude] checked before this ORDER

- The three files are on Wick in `~/work/claude/c477/run1/`: `kv-ptr-adv.uorbfy04` (`ef63baca…`), `kv-ptr-adv-ablated.uorbfy04` (`7aa53aa2…`), `nokv.uorbfy04` (`1ed60d17…`).
- claude-468's build (`ed3c5144…`) reads only `m2-fresh256`'s pins. claude-469's rebuild of the same kit (`3b9f59a3…`, from `80864529`) takes `--pin-inputs`, `--pin-labels` and `--panel-name`, and reproduced claude-468's digest field for field. `run-blind.sh` checks first that it gives claude-477's `m2-fresh256` digest for `s5000` (`64faae4f…`).
- The generator (`9fd248fc…`) and claude-476's sealed literals (`f76df984…`) are on Wick on their pins.
- Unit number: claude-478 had no folder, branch, PR or Wick folder.

## Work

1. **Draw:** a blind fresh-context claude agent draws one sealed panel from [draw/DRAW-BRIEF.md](draw/DRAW-BRIEF.md) with [draw/check.sh](draw/check.sh); it reports only shas and counts.
2. **Sheet:** [gate0q/SHEET.md](gate0q/SHEET.md), rated FIT by a non-author before the blind run.
3. **Blind run (Wick):** [gate0q/run-blind.sh](gate0q/run-blind.sh): kit identity, then `s5000`, ablated and `nokv` once each on the sealed panel.
4. **M1:** laptop replay digest and client replies equal Wick's on the sealed panel; laptop decode tok/s.
5. **REPORT:** the blind count against 52/128 first, then the per-wording breakdown; one notebook row. Stop.

## Native-space contract (D85)

No training, no code change. Replay oracle: 0 GPU diffs; client equals replay; laptop digest and replies equal Wick's.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-478/**`
- `docs/research/notebook/m4-serving.md` (one row)
