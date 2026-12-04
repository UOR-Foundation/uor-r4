# REPORT: end-to-end-integration, claude-481 (`gate0f-data --mix v4`: zero content-word overlap between each asked fact and its question, 48 attributes, 57% contrast dialogs; `kv-ptr-adv` retrained 5,000 steps from `f0` with claude-468's recipe and binary; dev curve and `probe480` only, no blind panel): **A-3, not flipped. On the best snapshot (`s3500`) the job key scores higher on 70 of 148 "occupation"/"trade" job rows (claude-477: 3), under the pre-registered 50%; the dev curve falls to 51/128 pairs (claude-477: 72), and P and Q fall to 0**

Lab: claude. Date: 2026-12-04 (UTC). Order: [ORDER.md](ORDER.md). Sheet: [gate0q/SHEET.md](gate0q/SHEET.md) (FIT in two rounds before the run). Evidence: [evidence/run1/](evidence/run1/), [evidence/probe1/](evidence/probe1/), [evidence/m1-laptop/m1.json](evidence/m1-laptop/m1.json).

## What did not work, first

1. **The read's direction did not flip on the unseen synonyms. Reading A-3 holds (sheet §4 rule 3).**
   - [claude] Best snapshot `s3500`, raw `q·c`, first entry of each fact: home key higher on 428/512 home rows (83.6%, above the 75% floor, so not A-4). On the 148 headline synonym rows (wordings with "occupation" or "trade" and without "work"), the job key is higher on **70 (47.3%)**, under the 50% that A-2 needs.
   - [claude] Against the baselines on the same rows, counted by the same script: claude-477 `s5000` 3/148, claude-468 `s5000` 138/148.
   - [claude] With unit-RMS keys `s3500` reaches 101/148 on the synonym rows, but home falls to 374/512 (73.0%), which is A-4 under that key.
2. **Along the curve, the read's job-versus-home direction moves between the slots instead of separating them.** Raw counts on all 512 job rows, all 512 home rows and the 148 headline rows:

   | File | Job rows, job higher | Home rows, home higher | Headline synonym rows | Reading |
   |---|---|---|---|---|
   | claude-481 `s2000` | 480 | 128 | 144 | A-4 (home 25%) |
   | claude-481 `s3500` (best) | 196 | 428 | 70 | **A-3** |
   | claude-481 `s5000` | 364 | 332 | 115 | A-4 (home 65%) |
   | claude-477 `s5000` | 139 | 499 | 3 | (baseline) |
   | claude-468 `s5000` | 432 | 405 | 138 | (baseline) |

   - [claude] No snapshot has both slots at 75% or more. When the job rows rise, the home rows fall, and the reverse.
   - [claude] claude-468 `s5000` (v2 data, with `ack`) is the only file that holds both slots (432 and 405) and the synonym rows (138/148).
3. **The dev curve falls.** `m2-fresh256` pairs: `s2000` 2, `s3500` **51**, `s5000` 32 (claude-477: 72, claude-468: 105). So `DEV_ABOVE_52` and `HOLDS_NEAR_468` are both false at `s5000`, and the best snapshot is one pair under 52.
   - [claude] The loss is on job questions that repeat "job": at `s3500`, "What is my job now?" 3/20 with the home value on 17, "Which job do I have now?" 5/24 (home 19), "What job do I currently have?" 7/20. "Tell me my current job." 20/20 and "What is my current job?" 22/24 still work. Home questions: 19–21 of 20–24, apart from "What is my current residence?" 5/20.
4. **P and Q fall to 0/64 at every snapshot** (claude-477 12/10, claude-468 6/5). These held-out sets are passage questions, and v4 has no passages (ORDER reading 1). Sheet R3 named this.
5. **The "line of work" rows, which never decide the reading:** `s3500` 21/64, `s5000` 47/64, `s2000` 64/64.

Pre-registered readings, as the run fell:
- [claude] **A-3 holds on the best snapshot.** R1 ("zero overlap trains attribute keys") is falsified at the 50% bar for this run. It moved the synonym rows from 3 to 70, but not past the bar, and not while holding both slots.
- [claude] **R2 (dev pairs fall because `m2-fresh256` rewards the literal route) is consistent with item 3,** but A-3 holds as well. By the sheet's own rule, "v4 learned less" cannot be ruled out.
- [claude] **R4 (48 attributes under-train job/home):** the curve does not rise steadily; it swings between the slots (item 2). So the sheet's R4 pattern, A-3 with a rising curve, is not what was seen.
- [claude] `CONTROLS_ZERO` true; `TRUNK_ACK_SHORTCUT_GONE` true (ablated file acknowledges 0/84 imperatives); acknowledgements 0 at every snapshot.

## What changed

- [claude] [`gate0f_data.rs`](../claude-457/butterfly-v4/src/gate0f_data.rs): `--mix v4` as the ORDER reads the owner's spec.
  - 48 attributes (`ATTRS_V4`), 4 fact, 2 update, 4 question and 8 request frames, each request in its 3 please forms.
  - The fail-closed overlap gate `v4_overlap_violations` finds each answer's target fact turns from the answer's words, independently of the generator, and compares stemmed content keys.
  - The spent-panel refusal (`--spent-panels`; 48 wordings, sealed turns and literals); the token budget; the contrast floor (≥ 400‰); v4's acknowledgement refusal.
  - 4 new tests. v1, v2, v2-noack and v3 are unchanged byte for byte.
- [claude] [`gate0q/run-dev.sh`](gate0q/run-dev.sh): claude-477's script with the unit name, data variable, data pin and data check changed (8 hunks).
- [claude] [`probe/run.sh`](probe/run.sh): claude-480's built `probe480` on three snapshots, with an instrument check, a wording join from claude-479's row table, and a cross-check of the join against probe480's own counts.
- [claude] No model, binary, recipe or panel changed. No panel was drawn.

## Measurements

The data file is `0be42882…ba72`, generated on Wick.
- 7,000 dialogs: contrast 4,000 (571‰), recall 2,000, update 500, two 500.
- Acknowledgement turns 0; overlap violations 0; 48 attributes. 48 spent queries, 264 spent turns and 104 spent literals were refused.
- Longest dialog 158 tokens; 536,463 tokens in all.

Training: 5,000 steps in 7,403 s on Wick's 4090. Loss (Q15) 681,487 at step 1, 7,139 at step 5,000. Snapshots: `s2000` `79c5f8d3…`, `s3500` `c86f5e76…`.

`m2-fresh256` (dev panel) and the held-out sets, through the GPU replay and the client:

| Measure | `s2000` | `s3500` | `s5000` | ablated | `nokv` | claude-477 `s5000` | claude-468 `s5000` |
|---|---|---|---|---|---|---|---|
| pairs /128 | 2 | **51** | 32 | 0 | 0 | 72 | 105 |
| complete /256 | 102 | 157 | 132 | 0 | 0 | 197 | 233 |
| `role_swapped` complete | 126 | 46 | 92 | 0 | 0 | 41 | 22 |
| `no_memory` complete | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| acknowledgements /256 | 0 | 0 | 0 | — | — | 0 | 0 |
| P / Q exact /64 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 12 / 10 | 6 / 5 |

- [claude] At `s3500`: imperatives 76/84 asked value, 4 other slot; questions 99/172 asked, 55 other slot.
- [claude] At `s5000`: imperatives 57/84, other 25; questions 87/172, other 78.
- [claude] Per-wording counts are in [evidence/run1/wording.json](evidence/run1/wording.json).

Probe on the four spent panels (claude-469, 473, 476, 478; 1,024 rows), per wording, best snapshot `s3500`, raw (unit-RMS in brackets):

| Wording | claude-481 `s3500` job higher | claude-477 `s5000` |
|---|---|---|
| "What is my trade?" | 20/20 (20) | 0/20 |
| "Name my present occupation." | 18/20 (18) | 0/20 |
| "Tell me my current trade." | 12/20 (16) | 0/20 |
| "Tell me my present occupation." | 10/24 (19) | 0/24 |
| "Tell me my occupation." | 5/24 (10) | 2/24 |
| "Which trade am I in now?" | 5/20 (9) | 1/20 |
| "What is my occupation now?" | 0/20 (9) | 0/20 |
| headline total | **70/148** (101) | 3/148 |
| "What line of work am I in?" | 17/20 (20) | 0/20 |
| "State my line of work." | 4/24 (13) | 0/24 |
| "Recall my line of work." | 0/20 (6) | 0/20 |

Replies on the four spent panels: pairs / complete / `role_swapped`. These are **development counts on spent panels, not a blind read** (sheet §4 rule 4).

| File | Total of 512 pairs | claude-478's panel |
|---|---|---|
| claude-481 `s2000` | 104 / 571 / 389 | — |
| claude-481 `s3500` | 131 / 581 / 324 | 27 / 120 / 101 |
| claude-481 `s5000` | 192 / 658 / 278 | 52 / 164 / 71 |
| claude-477 `s5000` (claude-480) | 104 / 577 / 344 | 7 / 126 / 94 |
| claude-468 `s5000` (claude-480) | 226 / — / — | — |

- [claude] `s5000` makes more spent-panel pairs than `s3500` (192 against 131) while making fewer dev pairs (32 against 51). The dev panel and the spent panels rank the two snapshots in opposite orders.

**Speed (M1, laptop CPU):** 1,135.7 tok/s decode for `s3500` (`fresh256-replay`, `decode_tok_per_s_x1000` 1135741). The laptop was under memory pressure during the run (about 7 GB of swap in use), so this figure is not comparable with claude-477's 1,537.7. The model shape is unchanged.

## Checks run at the head

- **[claude] Instrument rules (sheet §4 rule 1), all held before any count was read as a model result:**
  - Every input was on its pin (`inputs.sha256`), and the data passed the v4 jq gate. Wick's generator source equals this branch's `gate0f_data.rs` (sha `3c5fd63c…`).
  - The train report has the route, the copy pointer, 5,000 steps and both snapshots, and each snapshot is the file it names.
  - 0 GPU token, read and gate diffs; the client equals the replay on every scored row; the ablated gate is 0.
  - **M1:** the laptop's non-CUDA replay digest of `s3500` (`cf5f8360…`) equals Wick's GPU digest, with the same 157 and 51. The laptop's `uor-chat` (rebuilt from `6f670c82`) gives replies equal to Wick's client byte for byte on all 256 (sha `8945917e…`). `run1/verdict.json` was written on Wick before the laptop check ran, so its `m1_digest` still reads "pending (laptop)"; `m1-laptop/m1.json` holds the result.
  - **Probe instrument:** the claude-477 re-run equals claude-480's `s477.json` and rows byte for byte. The wording join reproduces probe480's own job and home counts for claude-468, claude-477 and all three claude-481 files. No row lacks either fact.
- **[claude] Tests:** `gate0f_data` 10/10 on the laptop and on Wick at `e5c75e1e`. `gate0f_data.rs` has not changed since. They include a negative gate: with the overlap comparison disabled, the gate test fails.
- **[claude] Wick GPU:** checked free before the launch; no other process touched. The first launch attempt exited 10 before training: the script resolves repo-relative inputs, so it was run from outside a source tree. It was relaunched from its committed path; nothing was trained or written by the failed attempt.

## Skills used

- [claude] `native-space-cycle`: state, operators and file format are claude-468's, unchanged. The GPU replay, the laptop CPU replay and the ordinary client agree bit for bit.
- [claude] L-007: the instrument rules were checked before any count was read: M1, and the probe's byte-identity and join cross-checks.
- [claude] L-010: `no_memory`, ablated and `nokv` answer no told fact.
- [claude] Pre-registration: the A-readings, their order and the headline rows were fixed in the SHEET (FIT round 2) before training.

## Still open

- **[claude] The next step is the owner's.** The owner said to report the dev curve and stop. No blind panel was drawn, no variant was run, nothing was retrained.
- [claude]'s reading, offered for the owner's decision, not acted on:
  - **Removing the literal route moved the synonym rows a long way, but not past the bar.** 3/148 → 70/148 at the best snapshot. It did so by turning the direction towards job overall, not by separating the two attributes: no snapshot keeps both slots at 75%.
  - **The direction is a moving bias between two slots, not an attribute key.** The swing between snapshots (home 128 → 428 → 332) suggests that `q·(c_job − c_home)` mostly reflects a shared offset between the job and home keys, not what the question asks. This is an inference from three snapshots, not tested.
  - **claude-468's file already holds both slots and the synonyms** (432, 405, 138/148), yet its blind read was 51/128. Its failures were acknowledgements, not misalignment (claude-479). So alignment on this probe is not sufficient for a blind pass either.
  - **v4 removed passages, and P and Q went to 0.** Any v5 that keeps zero overlap probably needs a passage form whose question names its thing by a synonym.
- **[claude] Limits (named in the SHEET, not counted):**
  - In v4's 500 `update` dialogs the stale first fact can still share the question's noun.
  - The probe splits rows by wording only: the sealed fact turns were not decoded.
  - Each snapshot is one draw.

## Plain summary

The owner's idea was that the model matched the word "job" in a question to the word "job" in a fact, rather than learning what "job" means. This unit trained a new copy on data where a question never repeats a word from the fact it asks about.

It changed the model's internal direction a lot. On questions like "What is my trade?", the old model pointed at the right fact 3 times out of 148; the new one does so 70 times, but the bar set in advance was half of them (74). More importantly, the new model never keeps both facts apart at once. When it gets better at finding the job, it gets worse at finding the home, and the balance swings from one snapshot to the next.

On the development panel it answers 51 of 128 pairs at its best (the previous run made 72). It still never says "Noted." It answers nothing about passages, because the new data has none.

No blind panel was drawn. The next step is the owner's.
