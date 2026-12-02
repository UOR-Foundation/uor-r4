# REPORT: end-to-end-integration, claude-471 (Gate 0k, Arm A: claude-470's `kv-ptr-adv` run repeated from `f0` with the token embeddings and trunk layers 0–3 frozen, v3 data unchanged, dev scores only): **CLEAN on dev: `s5000` made 60/128 pairs on `m2-fresh256` (bar 52; claude-470: 44), "current" job wordings recovered to 73/84 own fact (claude-470: 0/84), controls 0. But the shortcut moved: the two job wordings with "now" fell from 44/44 to 3/44. No panel was drawn; the unit stops for the owner.**

Lab: claude. Date: 2026-12-02 (UTC). Order: [ORDER.md](ORDER.md). Sheet: [gate0k/SHEET.md](gate0k/SHEET.md). Evidence: [evidence/run1/](evidence/run1/).

## What did not work, first

- [claude] **The cue-word shortcut is not gone; it moved.** Freezing the lower trunk fixed the "current" job wordings and broke the "now" job wordings:

  | Job wording | claude-470 `s5000` (all trained) | claude-471 `s5000` (lower trunk frozen) |
  |---|---|---|
  | "What is my current job?" | 0/24 | 24/24 |
  | "Remind me of my current job." | 0/20 | 18/20 |
  | "Tell me my current job." | 0/20 | 18/20 |
  | "What job do I currently have?" | 0/20 | 13/20 (3 other, 4 neither) |
  | "Which job do I have now?" | 24/24 | **3/24** (20 home fact) |
  | "What is my job now?" | 20/20 | **0/20** (20 home fact) |

  [claude]'s reading: the read still decides job versus home from one cue word, not from the subject noun. Freezing changed which word carries the wrong weight. This bears on the blind read: a freshly drawn panel whose wordings put an unseen cue word with "job" may meet the same failure.
- [claude] The four home wordings with "now" and "currently" stayed right (18–22 of 20–24 each), so, in [claude]'s reading, the "now" failure is job-specific, the mirror image of claude-470's "current" failure.
- [claude] `role_swapped` completes 52/256 on `s5000` (claude-470: 84). It is a reported measure, not part of CLEAN; it is lower than claude-470's, not 0.
- [claude] P 4/64 and Q 6/64 exact on `s5000`, below claude-470's 9 and 8. SHEET R4 (freezing costs capacity) predicted this direction; the ranges (0–15) were met.
- [claude] **Instrument slip, not a model result:** `run-dev.sh` exited 5 at its last summary line (`jq '.[] | {…}'` on an object). `verdict.json` was already written; the three freeze checks had passed in the run (log lines 109–111). The line is fixed in this PR (no `.[]`); the summary it would have printed is in the Measurements section, read from the saved freeze-check files.

## What changed

- [claude] One training change: `gate0b-train --freeze-below 4` (learning rate 0 on the token embeddings and layers 0–3, 165 AdamW slices, 5,784,576 of 10,899,969 parameters). Code, tests and the freeze check are as described in the SHEET; binary `284a1722d18ec01268585af2e4fb13d8ac2a718e025fadcba3a0d71bd4a28d41`, built on Wick from `44ee6a7a` plus this unit's kit patch.
- [claude] Everything else is claude-470's: v3 data `03987e05…9561`, `f0` `8b67ccef…a90f`, seed 20261130, 5,000 steps, batch 32, the schedule and the advancing copy pointer, `--kv-trunk-grad`.

## Measurements

[claude] From [verdict.json](evidence/run1/verdict.json) and [wording.json](evidence/run1/wording.json):

| Measure | `s2000` | `s3500` | `s5000` | ablated | `nokv` |
|---|---|---|---|---|---|
| `m2-fresh256` pairs | 57 | 55 | **60**/128 | 0 | 0 |
| `m2-fresh256` complete | 181 | 161 | 187/256 | 0 | 0 |
| "current" job own fact | 67 | 76 | **73**/84 | 0 | 0 |
| "current" home own fact | 78 | 61 | 84/88 | 0 | 0 |
| P / Q exact (of 64) | 0 / 0 | 5 / 4 | 4 / 6 | 0 / 0 | 0 / 0 |
| `no_memory` complete | 0 | 0 | 0 | 0 | 0 |
| `role_swapped` complete | 57 | 53 | 52 | 0 | 0 |

- [claude] `CLEAN` true: pairs ≥ 52, `no_memory` 0, ablated and `nokv` 0 on P, Q and `m2-fresh256`, "current" job > 42/84. `DEV_SANITY_PASS` true.
- [claude] The "now" job miss is present at every snapshot (s2000 1/24 and 0/20; s3500 3/24 and 0/20), so it was never right early and lost later (SHEET R3); [claude]'s reading is that it formed from the start.
- [claude] Freeze checks against `f0`, all pass: 165 frozen slices, 0 moved; 91 unfrozen slices moved (head 9, layer 4 41, layer 5 41); vocab tables and carry band equal. Checkpoints `s2000` `4b712db7…36cd5`, `s3500` `cea6224e…d9b6`, `s5000` `e820d913…101f`.
- [claude] Training wall time 7,622 s on Wick's 4090; $0, no pod.

## Checks run at the head

- [claude] Every input on its pin ([inputs.sha256](evidence/run1/inputs.sha256)); the train report has 5,000 steps, both snapshots, `freeze_below` 4, 165 frozen slices.
- [claude] GPU replay 0 diffs; the ordinary client equals the replay on every scored row (text and stop).
- [claude] 28/28 kit tests on Wick at the pinned binary; the GPU freeze test fails with the freeze line removed (negative gate, in the SHEET).
- [claude] Replaying the verdict code on claude-470's committed evidence reproduces claude-470's numbers (0/84, 88/88, 44 pairs, CLEAN false).

## Skills used

- [claude] `native-space-cycle`: the freeze is a rate-0 mask inside the one native optimizer path; the saved file format and the client are unchanged, and the freeze check verifies the frozen bytes in the served file, not in memory.

## Still open

- [claude] **The owner's next step.** Per the ORDER, a clean dev result means proposing the one-shot blind read on a newly drawn sealed panel. [claude]'s reading of the "now" table: the blind read may fail on whichever unseen cue word its wordings carry, as "residence" did in claude-469 and "current" did in claude-470. That is the owner's call; nothing is drawn here.
- [claude] No Arm B, no data change, no tokenizer change (hard stop).
- [claude] `main` does not build `uor-r4-tokenizer` (`encode_with_user_range`), so this unit was built from `44ee6a7a`.

## Plain summary

Keeping the bottom of the model fixed brought the dev score to 60 of 128 pairs, past the 52 bar, with every control at 0. It also fixed the "current job" questions, which the last run always got wrong. But two other job questions, the ones ending in "now", went from always right to almost always wrong. The model still picks "job or home" from one word rather than from the word "job" itself; freezing only changed which word fools it.
