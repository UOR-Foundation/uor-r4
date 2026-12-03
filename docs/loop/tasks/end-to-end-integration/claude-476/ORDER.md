# ORDER: end-to-end-integration, claude-476 (controls on claude-474's frozen `s2000`, then, if both controls are 0, one blind M2 read of it on a newly drawn sealed panel; no training)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-474](../claude-474/REPORT.md) and [claude-475](../claude-475/REPORT.md).

## Owner approval

After claude reported claude-475's dev result, Casey (owner) sent this message in the [claude] top session's chat at `2026-12-03T00:43:12Z` (the session transcript's timestamp), as one pasted block. Quoted verbatim:

> Good catch on the root cause—supervising all ~169 tokens (including `User:` turns and role markers) on 32 D87 rows turned >90% of the gradient into transcript continuation and broke EOS. Go ahead and finish closing out and merging `claude-475` as a clean negative.
> Before we spend another 2.5 hours training a token-weighted replay arm, let's check what we already have on Wick: `claude-474` `s2000` (`41fedee0…fa94`) already hit 75/128 dev pairs with both unseen `"current"` (53/84) and `"now"` (34/44) working, `role_swapped = 35`, and `no_memory = 0`, and we never blind-tested it because `s5000` overfit.
> Once `claude-475` is merged, please open a short unit (`claude-476`, $0, no training) to:
>
> 1. Run `ablated` and `nokv` controls on `claude-474` `s2000` (`41fedee0…fa94`) plus M1 parity/speed check.
> 2. If `ablated == 0` and `nokv == 0`, draw one fresh blind panel and score `claude-474` `s2000` against the M2 bar (≥ 52/128 pairs, `role_swapped ≤ complete/4`, `no_memory == 0`).
> 3. Report the blind result and stop—if it passes, M2 is done; if it misses, we'll use the failure breakdown to spec an assistant-only, token-balanced (~15–20% replay token share) training run next.

[claude]'s reading:
- "ablated == 0" and "nokv == 0" mean 0 pairs and 0 complete rows for each file, with 0 P and Q fact hits, as in claude-473. Step 1 runs on `m2-fresh256`, the panel `s2000`'s 75 pairs came from; step 2 scores the same three files once more on the sealed panel, and the blind verdict needs them at 0 there too.
- "if it passes, M2 is done" is the owner's call on the result; this unit reports the count against the bar and proposes the M2 decision card, as claude-473's ORDER did.
- On sequencing: this ORDER is committed while claude-475's PR (#4424) is in the merge queue. The unit reads none of claude-475's files and changes none, and nothing here runs on the GPU before #4424 has merged.

## What [claude] checked before this ORDER

- **The frozen file is on Wick:** `~/work/claude/c474/run1/kv4-s2000.uorbfy04`, sha256 `41fedee039c671c713ebb0c7565beb15728d7692d2751c199840a29a724cfa94`. claude-474 ablated and scored only `s5000`, so `s2000` has no ablated file yet; this unit makes it with claude-474's own `gate0b-ablate --target copy`.
- **The binaries that wrote `s2000`** are on Wick: claude-474's CUDA `butterfly-v4` (`36996ed4…70cc4`) and `uor-chat` (`bc1eb3f9…7614`), built from `db7a7ed0` with the integer crate from `6f670c82` (`main`'s does not compile). Their `fresh256-replay` takes `--pin-inputs`, `--pin-labels` and `--panel-name` (claude-469).
- **claude-473's blind kit** (draw brief, `check.sh`, `run-blind.sh`) was used once and works. This unit copies it, changing paths, the unit name, the pins and the files scored, and adds claude-473's sealed literals to the panels the draw must avoid.
- **The generator** is claude-469's `m2-fresh-heldout-panel-instrument` (`9fd248fc…3036`), present on Wick and the one claude-473 used.
- **Unit number:** claude-476 had no folder, branch or PR, and no folder on Wick.

## Work

1. **Controls on `m2-fresh256` (Wick):** make `s2000-ablated` with `gate0b-ablate --target copy`; score `s2000`, `s2000-ablated` and claude-466's `nokv` (`1ed60d17…e1c0`) on P, Q and `m2-fresh256` through the replay (`--gpu`, every head compared) and the ordinary client. `s2000` must give claude-474's numbers again (75 pairs, 201 complete). Script: [gate0o/controls.sh](gate0o/controls.sh).
2. **M1:** the laptop client equals Wick's on `m2-fresh256` for `s2000`, the laptop CPU replay digest equals Wick's, and the laptop decode tok/s.
3. **Stop rule:** if `s2000-ablated` or `nokv` is not 0 (pairs, complete, P and Q fact hits), report and stop: no panel is drawn.
4. **Draw:** a blind fresh-context claude agent draws one sealed 256-row / 128-pair panel from [draw/DRAW-BRIEF.md](draw/DRAW-BRIEF.md) with [draw/check.sh](draw/check.sh) (fail-closed, now also refusing claude-473's sealed literals). It reports only shas and counts.
5. **Sheet:** [gate0o/SHEET.md](gate0o/SHEET.md), rated FIT by a non-author before the blind run.
6. **Blind run (Wick):** [gate0o/run-blind.sh](gate0o/run-blind.sh) scores `s2000`, `s2000-ablated` and `nokv` once on the sealed panel; then M1 on the panel.
7. **REPORT** with the blind pair count against 52/128 first, then the per-wording breakdown; one notebook row. Then stop for the owner.

## Native-space contract (D85)

- **State, operator, file:** unchanged. No training, no code change.
- **Replay oracle:** 0 token, read and gate diffs on all four heads; client equals replay on every scored row; the laptop digest and replies equal Wick's.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-476/**`
- `docs/research/notebook/m4-serving.md` (one row)
