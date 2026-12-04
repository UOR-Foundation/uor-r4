# ORDER: end-to-end-integration, claude-484 (one blind M2 read of claude-483's `s100` on a newly drawn sealed panel; no training)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-483](../claude-483/REPORT.md) and [claude-478](../claude-478/REPORT.md).

## Owner approval

Casey (owner) sent this in the [claude] top session's chat at `2026-12-04T08:53:31Z` (transcript timestamp), as one pasted block. Quoted verbatim:

> `claude-483 s100` cleared every single substantive bar—106/128 dev, 7/9 P/Q, 392 job / 438 home / 128 synonyms, 255/512 spent pairs (69, 84, 42, 60; avg 63.8/128) with 18.0% `role_swapped`, 0/256 active acks, and 1,563 tok/s on M1—missing only the dev-only ablated-ack proxy (`20/84` vs. `≤ 5`, already down 3× from `claude-468`'s `64/84`).
> Please run a blind M2 qualification read on `claude-483 s100` (`claude-484`, $0, no training):
>
> 1. Draw one fresh sealed blind panel (0 overlap against `v1`/`v2`/`v2-noack`/`v3`/`v4`, `m2-fresh256`, and all four prior sealed panels `claude-469`, `473`, `476`, `478`).
> 2. Score `claude-483 s100`, its `ablated` copy, and `nokv` on Wick + M1 laptop parity and decode speed check.
> 3. Evaluate against the M2 bar (≥ 52/128 pairs, `role_swapped ≤ complete/4`, `no_memory == 0`, `ablated == 0`, `nokv == 0`).
> 4. Report the verdict and per-wording breakdown (after the verdict) and stop—if it passes, prepare the M2 decision card for my review; if it misses, do not start a variant or retrain until we inspect the breakdown.

[claude]'s reading:
- "0 overlap" is enforced as in claude-478: [draw/check.sh](draw/check.sh) refuses, fail-closed, any value word or wording found in `gate0f_data.rs`, the v1, v2, v2-noack, v3 or v4 training file, the `m2-fresh256` generator, the historical curricula, claude-451's drawn sets, or the sealed literals of claude-469, claude-473, claude-476 and claude-478. The generator adds exact, n-gram and edit-distance checks. Against claude-478, this unit adds v4 (`0be42882…`) and claude-478's literals (`55b5c047…`), both pinned.
- The M2 bar is the owner's, as quoted; it is claude-478's bar. "`ablated == 0`" and "`nokv == 0`" are read as 0 pairs and 0 complete each.
- The ablated copy is claude-483's own `kv-ptr-adv-s100-ablated.uorbfy04` (`f74192ed…`), made in claude-483 with `gate0b-ablate --target copy`. It is not remade.
- The drawer is a fresh-context claude agent: a **same-lab draw**, open to a later cross-lab audit (§5.5), as in claude-469 to claude-478.
- On a pass, this unit writes the M2 decision card for the owner and claims nothing; on a miss, it reports and stops.

## What [claude] checked before this ORDER

- The three files are on Wick in `~/work/claude/c483/run1/`: `kv-ptr-adv-s100.uorbfy04` (`f2f33002…`), `kv-ptr-adv-s100-ablated.uorbfy04` (`f74192ed…`), `nokv.uorbfy04` (`1ed60d17…`).
- **Kit identity:** claude-469's CUDA kit (`butterfly-v4` `3b9f59a3…`, `uor-chat` `21323895…`) replayed `s100` on `m2-fresh256` to claude-483's digest (`8f280bc4…`), 106 pairs, 234 complete, 0 GPU diffs, before any panel exists.
- The generator (`9fd248fc…`) and all four prior sealed literals files are on Wick on their pins; `check.sh` passed every reference pin in a dry run with no literals.
- Unit number: claude-484 had no folder, branch, PR or Wick folder.

## Work

1. **Draw:** a blind fresh-context claude agent draws one sealed panel from [draw/DRAW-BRIEF.md](draw/DRAW-BRIEF.md) with [draw/check.sh](draw/check.sh); it reports only shas and counts.
2. **Sheet:** [gate0t/SHEET.md](gate0t/SHEET.md), rated FIT by a non-author before the blind run.
3. **Blind run (Wick):** [gate0t/run-blind.sh](gate0t/run-blind.sh): kit identity, then `s100`, ablated and `nokv` once each on the sealed panel.
4. **M1:** laptop replay digest and client replies equal Wick's on the sealed panel; laptop decode tok/s.
5. **REPORT:** the blind count against 52/128 first, then the per-wording breakdown; one notebook row. On a pass, an M2 decision card for the owner. Stop.

## Native-space contract (D85)

No training, no code change. Replay oracle: 0 GPU diffs; client equals replay; laptop digest and replies equal Wick's.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-484/**`
- `docs/research/notebook/m4-serving.md` (one row)
