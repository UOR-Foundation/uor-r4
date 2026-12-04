# REPORT: end-to-end-integration, claude-483 (claude-468 `s5000` with its trained read kept, `--resume-kv`, trained on for 200 steps on claude-477's `v2-noack` data at a flat rate of 256; dense snapshots `s25`–`s200`; dev curve, `probe480`, the owner's bar and M1 only, no blind panel): **no snapshot clears the owner's bar. The one part every snapshot fails is `TRUNK_ACK_SHORTCUT_GONE`: with the read ablated, the trunk still acknowledges 45, 63, 20, 34 and 63 of the 84 imperatives (bar ≤ 5). Every other part holds at `s100`: job 392, home 438, synonyms 128, spent `role_swapped` 130/722 (18%), P/Q 7/9 and spent-panel pairs 255/512. The other four snapshots also fall short on spent pairs (239–249)**

Lab: claude. Date: 2026-12-04 (UTC). Order: [ORDER.md](ORDER.md). Sheet: [gate0s/SHEET.md](gate0s/SHEET.md) (two non-author reviews, both FIT, before the run). Evidence: [evidence/run1/](evidence/run1/), [evidence/probe1/](evidence/probe1/) (with [bar.json](evidence/probe1/bar.json)), [evidence/m1-laptop/m1.json](evidence/m1-laptop/m1.json).

## What did not work, first

- **[claude] The read-less trunk still acknowledges.** With the copy gate ablated, claude-468 `s5000` acknowledged 64 of the 84 `m2-fresh256` imperatives ("Noted."). After `v2-noack` training the counts are 45 (`s25`), 63 (`s50`), 20 (`s100`), 34 (`s150`) and 63 (`s200`).
  - So `TRUNK_ACK_SHORTCUT_GONE` is false at every snapshot, and no snapshot clears the owner's bar.
  - The count does not fall steadily. It drops to 20 at `s100` and climbs back to 63 by `s200`.
  - Rival R1 (the shortcut needs more than 200 steps at rate 256) is not falsified.
  - For comparison, claude-482 reached 0/84 by `s200` on v4 at twice the rate. claude-477 had 0/84 too, but its trunk was trained on `v2-noack` from `f0`, not from a trunk that had already learned to acknowledge.
- **[claude] Spent-panel pairs pass 250 only at `s100` (255).** The other snapshots have 248, 249, 239 and 245. claude-482's `s200` had 287 with v4. Rival R3 holds at four of the five snapshots.
- **[claude] The ablation predictions missed at three snapshots.** The SHEET predicted 0–50 at `s50` and 0–20 at `s150` and `s200`; the counts were 63, 34 and 63. Every other prediction landed inside its range.
- **[claude] No blind panel was drawn.** None was owed: no snapshot cleared the bar.

## What changed

- **No code and no data.** The binary is claude-482's (`56575a69…`), the base is claude-468 `s5000` (`2770e0d0…`), and the data is claude-477's `v2-noack` file (`0a3fdf87…`), all on their pins.
- **The run:** 200 steps at `--lr-q8 1024`, which in SFT mode is a flat rate of 256 (the train report's curve reads 256 at every logged step), with snapshots at 25, 50, 100 and 150. Training took 304 s on Wick's GPU.
- **The scripts:** [gate0s/run-dev.sh](gate0s/run-dev.sh) is claude-482's run with the data, rate, steps and snapshots changed. [probe/run.sh](probe/run.sh) is claude-482's with five snapshots. [probe/bar.sh](probe/bar.sh) is new: it computes the owner's bar per snapshot and the SHEET's best-snapshot rule.

## Measurements

Dev curve (`m2-fresh256` unless named; every ablated file and `nokv` give 0 on P, Q and `m2-fresh256` complete):

| Measure | claude-468 s5000 | s25 | s50 | s100 | s150 | s200 |
|---|---|---|---|---|---|---|
| pairs /128 | 105 | 106 | 103 | 106 | 105 | 105 |
| complete /256 | 233 | 234 | 231 | 234 | 233 | 233 |
| `role_swapped` complete | 22 | 22 | 23 | 22 | 23 | 23 |
| acknowledgement replies, read active (all 256) | 0 | 0 | 0 | 0 | 0 | 0 |
| imperatives the ablated file acknowledges /84 | 64 | 45 | 63 | 20 | 34 | 63 |
| P / Q exact /64 | 6 / 5 | 9 / 8 | 9 / 9 | 7 / 9 | 10 / 9 | 10 / 9 |

`probe480` on claude-479's four spent panels (1,024 rows; raw `q·c`, first entry; job rows count "job key higher", home rows "home key higher"; spent pairs and `role_swapped` are part 2 totals over 512 pairs). These are development counts on spent panels, not a blind read.

| Row group | claude-468 s5000 | claude-482 s200 | s25 | s50 | s100 | s150 | s200 |
|---|---|---|---|---|---|---|---|
| job rows /512 (bar ≥ 384) | 432 | 459 | 407 | 418 | 392 | 427 | 399 |
| home rows /512 (bar ≥ 384) | 405 | 333 | 431 | 430 | 438 | 393 | 423 |
| headline synonym rows /148 (bar ≥ 120) | 138 | 134 | 133 | 134 | 128 | 136 | 129 |
| spent-panel pairs /512 (bar > 250) | 226 | 287 | 248 | 249 | **255** | 239 | 245 |
| spent `role_swapped` / complete (bar ≤ ¼) | 106 / 689 | 225 / 771 | 125 / 718 | 119 / 720 | 130 / 722 | 132 / 709 | 121 / 705 |

The owner's bar per snapshot, from `bar.sh` ([bar.json](evidence/probe1/bar.json)):

| Snapshot | failing parts |
|---|---|
| s25 | shortcut gone; spent pairs > 250 |
| s50 | shortcut gone; spent pairs > 250 |
| **s100** | **shortcut gone only** |
| s150 | shortcut gone; spent pairs > 250 |
| s200 | shortcut gone; spent pairs > 250 |

- **Cleared:** none. **Best snapshot (SHEET rule 4, none cleared):** the most dev pairs, the later one on a tie. That is `s100`, tied with `s25` at 106.
- **Rivals:**
  - **R1** (the shortcut needs more steps) is not falsified.
  - **R2** (`v2-noack` pulls the read toward home) is falsified: job stays ≥ 392 at every snapshot, and home rises above claude-468's 405 at four of the five.
  - **R3** (the spent-panel gain fades) holds except at `s100`.
  - **R4** (a restart jolt) is falsified: `s25` keeps 106 dev pairs and both slots ≥ 384.

## Checks run at the head

- **[claude] Instrument rules (SHEET §4 rule 1), all held before any count was read as a model result:**
  - Every input was on its pin (`inputs.sha256`), and the data passed claude-477's `v2-noack` check.
  - The binary replayed claude-468 `s5000` to claude-468's recorded digests on P (`5d889eb9…`), Q (`223ef89d…`) and `m2-fresh256` (`82387a4c…`).
  - The train report has `resume_kv.gpu_parity_0_diff` true with the base `2770e0d0…`, 200 steps, `lr_q8_init` 1024, a rate of 256 at every curve entry, and snapshots at exactly 25, 50, 100 and 150.
  - 0 GPU token, read and gate diffs. The client equals the replay on every scored row, and every ablated gate is 0.
  - **M1:** for `s100` (the best snapshot; no snapshot cleared the bar, so no other was owed), the laptop's non-CUDA replay digest equals Wick's GPU digest (`8f280bc4…`, 234 complete and 106 pairs). The laptop's `uor-chat` client folder is byte-identical to Wick's on all 256 rows (`e0147074…`). Laptop decode is 1,563 tok/s. `run1/verdict.json` was written on Wick before the laptop check, so its `m1_digest` still reads "pending (laptop)"; `m1-laptop/m1.json` holds the result.
  - **Probe instrument:** the claude-477 re-run equals claude-480's `s477.json` and `s477-rows.json` byte for byte, checked with `cmp` on Wick. The probe's console log was lost to a doubled redirect in the launch line; the result files and the `cmp` are the record.
- **[claude] Wick GPU:** checked free before the launch; no other process touched. The first launch stopped at the input-pin check (exit 10, before any output or GPU use) because the script expects the repo's folder layout. It was relaunched from a mirror of claude-482's layout, with the same committed script (`66930814…`).

## Skills used

- [claude] `native-space-cycle`: state, operators and file format are claude-468's, unchanged. The GPU replay, the laptop CPU replay and the ordinary client agree bit for bit.
- [claude] L-007: the instrument rules, M1 and the probe's byte identity were checked before any count was read.
- [claude] L-010: `no_memory`, every ablated file and `nokv` answer no told fact.
- [claude] Pre-registration: the owner's bar, the readings of it, the best-snapshot rule and the M1 rule were fixed in the SHEET, rated FIT before training.

## Still open

- **[claude] The next step is the owner's.** The owner said "Report the curve and stop". No blind panel was drawn, no variant was run, nothing was retrained.
- [claude]'s reading, offered for the owner's decision, not acted on:
  - **`v2-noack` keeps everything except the shortcut.** Both slots, the synonyms, P/Q and the `role_swapped` share all hold at every snapshot. This is the balance claude-482 lost on v4.
  - **But `v2-noack` does not remove the read-less acknowledgement in 200 steps.** v4 did, by `s200` in claude-482. Neither run separates why. Two candidates: v4's zero-overlap questions give the trunk no surface cue to answer from, or claude-482's rate was twice as high.
  - **`s100` misses the bar on that one part only.** With the read present it never acknowledges (0 of 256 rows at every snapshot); the shortcut shows only when the read is removed.
- [claude] Follow-up outside this unit: `main`'s `butterfly-v4` still does not build after PR #4139. That belongs to the lab that owns `discrete_d11.rs`.

## Plain summary

We trained the checkpoint that held both facts best (claude-468) for 200 more steps, gently, on the data with passages and no "Noted." replies. It kept everything we wanted on the dev panel: 103–106 of 128 pairs, passage questions still answered, and never "Noted." while its memory read is on. On the old test panels, it now finds the right fact for both job and home questions far more evenly than the last attempt did. But when we switch its memory read off, the model underneath still answers between 20 and 63 of 84 commands with "Noted.", and the goal was at most 5. The best snapshot (after 100 steps) met every other goal, including 255 of 512 pairs on the old panels. No snapshot met all the goals together, so no blind panel was drawn, and the next step is the owner's.
