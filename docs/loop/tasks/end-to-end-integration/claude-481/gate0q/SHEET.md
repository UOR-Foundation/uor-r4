# Pre-registration sheet: Gate 0q, `kv-ptr-adv` retrained 5,000 steps from `f0` on the `--mix v4` data (zero content-word overlap between each asked fact and its question) with claude-468's recipe and binary; a development curve on P, Q and `m2-fresh256`, then `probe480` on the best snapshot (`claude-481`)

Lab: claude. Date: 2026-12-03 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-03T21:46:41Z.

## 1. Why this run now

- **claude-479** found that fine-tuning puts the job/home direction into the read's query: claude-477's `q` separates the 48 spent wordings at about 80–84% (leave-one-wording-out integer probes).
- **claude-480** found that the stored keys do not line up with it. On claude-477 `s5000`'s 365 failing job rows, the job key scores higher on 21 raw and on 85 with equal-length keys. Every "occupation", "trade" and "line of work" wording flips 0 to 2 rows; the flips come from wordings that contain "job" or "work".
- **The owner's diagnosis:** `v2` and `v2-noack` let the read solve training by matching a repeated literal noun ("job" in the fact, "job" in the question). The key then encodes the noun, not the attribute.
- **The question:** with the model, binary and recipe unchanged and only the data objective changed (no asked fact shares a content word with its question; 48 attributes; 57% contrast dialogs), does `q · (c_job − c_home)` turn positive on the unseen synonyms, and what does the development curve do?

## 2. The real conversation (what must be answered)

A failing row of claude-478's spent panel, shape only (the values stay sealed on Wick):

```
User: <fact giving the job, value A>
User: <fact giving the home, value B>
User: Tell me my occupation.
Assistant:                 accepted: "<value A>."      claude-477 s5000: "<value B>." (q·c_home > q·c_job)
```

A v4 training dialog of the same shape (contrast kind; the gate checks every one):

```
User: I work as <V1>.                       fact turn for the asked slot
User: I settled in <V2>.
User: How do I make money?                 no content word shared with "I work as <V1>." ("What do I do for work?" is not eligible here)
Assistant: <V1>.
```

The probe reads the first kind directly (§3, Probe). The development panel shows a related kind whose question does share words with its fact ("My current job is …" / "What is my current job?"), so it also measures whether v4 loses the literal-match route.

## 3. Design

- **Data:** `gate0f-data --mix v4` ([`gate0f_data.rs`](../../claude-457/butterfly-v4/src/gate0f_data.rs)), generated on Wick (the sealed literals are read there), sha `0be42882…ba72`.
  - Inputs: laptop dictionary `be41ad97…`, tokenizer `a9fb13f7…`, the held-out S/M/W/P/Q files and `m2-fresh256` pins as in claude-468, and claude-479's four-panel list (`0cd7ba72…`), whose sealed panels the generator opens on their own pins.
  - 7,000 dialogs: contrast 4,000 (571‰), recall 2,000, update 500, two 500. No passage, `third` or `ack` kind. Longest 158 tokens, 536,463 in all (v2-noack: 175 and 590,168).
  - 48 attributes (the 20 old slots' meanings plus 28 everyday ones), each with 3 nouns, 2 fact sentences, 1 update sentence, 2 questions and 1 request core. Asks: 3,808 `?` questions and 3,692 requests (1,220 ending ", please.", 1,245 starting "Please").
  - **Gates in the generator, all fail closed and all 0 or met on this file:** acknowledgement turns 0; content-word overlap violations 0 (every answer's target fact turn is found from the answer's words, independently of the generator, and checked against the question with stems compared); contrast share ≥ 400‰; every new word ≤ 5 tokens; no generated turn equals a sealed turn or contains a spent wording; no table word shares a key with the 48 spent wordings unless v1, v2 or v3 already used it (19 keys refused, among them "occupation", "trade", "employment", "earn", "reside", "address", "whereabout"); value words never share a key with any wording.
  - Tests: 10/10 on the laptop and on Wick, including a negative gate (the overlap gate's comparison disabled makes the gate test fail).
  - The same build reproduces v1 `473efa7b…`, v2 `d438b71c…`, v2-noack `0a3fdf87…` and v3 `03987e05…` byte for byte (v2-noack also on Wick).
- **Training ([`run-dev.sh`](run-dev.sh), Wick):** claude-477's script with the unit name, the data pin and the data check changed (diff: 8 hunks, all of those). claude-468's command and CUDA binary `ed3c5144…bca16`, unchanged:
  - `kv-ptr-adv` from `f0` (`8b67ccef…a90f`), `--kv-trunk-grad`, the advancing copy pointer, no `--freeze-below`;
  - `--steps 5000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --snapshot-at 2000,3500`.
- **Arms and scoring:** as claude-477. `s2000`, `s3500`, `s5000`; `ablated` = copy gate 0 on `s5000`; `nokv` = claude-466's file (`1ed60d17…e1c0`). Each on P, Q and `m2-fresh256` through the GPU replay (0 diffs) and claude-468's `uor-chat` (`21323895…30c5`), which must agree on text and stop.
- **Best snapshot:** the one with the most `m2-fresh256` pairs; on a tie, the later one (ORDER reading 8; the script's `max_by` keeps the last maximum).
- **Probe (after the run, CPU on Wick, read-only):** claude-480's built `probe480` binary (`7b6f15f9…0ddc`, claude-469's kit tree plus [probe480.rs](../../claude-480/probe/probe480.rs)) on the best snapshot over claude-479's four spent panels (1,024 rows: 512 job, 512 home).
  - **Instrument check first:** the same binary re-run on claude-477 `s5000` must give claude-480's committed `s477.json` byte for byte. If it does not, the probe is an instrument failure.
  - The scaled-gain arm is run (the binary needs a value; claude-477's 5340 is passed) but not read.
  - Read: per row, the sign of `q·c_job − q·c_home` at the first entry of each fact (raw, and with unit-RMS keys), joined on Wick to each row's query wording. The same join is made for claude-477's and claude-468's committed-run rows (claude-480's `s477-rows.json`, `s468-rows.json`), so all three files are counted on the same rows.
  - **Synonym rows:** the job rows whose wording contains "occupation", "trade" or "line of work" (the owner's named synonyms). The headline set leaves out every wording containing "work" (§4 rule 3). Counted per wording; only wordings, counts and shas are committed.
  - **All three snapshots are probed** (about 10 CPU minutes each, FIT nit 3), so the alignment curve can be read beside the dev curve. The A-reading is taken on the best snapshot, as the ORDER fixes it.
- **M1:** the laptop's non-CUDA `fresh256-replay` digest of the best snapshot on `m2-fresh256` must equal Wick's, and the laptop's `uor-chat` replies must equal Wick's. Decode tok/s is measured on the laptop.
- **No panel is drawn in this unit,** whatever the result (owner: "no blind panel until we review it").

## 4. Predictions and decision rules (set before any reply is seen)

| Measure (`m2-fresh256` unless named) | claude-468 s5000 (v2) | claude-477 s5000 (v2-noack) | v4 s2000 | s3500 | s5000 | ablated | `nokv` |
|---|---|---|---|---|---|---|---|
| pairs /128 | 105 | 72 | 20–90 | 30–100 | 30–100 | 0 | 0 |
| complete /256 | 233 | 197 | 120–230 | 140–235 | 140–235 | 0 | 0 |
| `role_swapped` complete | 22 | 41 | ≤ 80 | ≤ 70 | ≤ 70 | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| acknowledgement replies (all 256) | 0 | 0 | ≤ 2 | ≤ 2 | ≤ 2 | — | — |
| imperatives the ablated file acknowledges /84 | 64 | 0 | — | — | — | ≤ 5 | — |
| P / Q exact /64 | 6 / 5 | 12 / 10 | 0–15 | 0–15 | 0–15 | 0 | 0 |

The ranges are wide on purpose: v4 changes every table, removes passages and the `third` kind, and trains no question that repeats its fact's words, while every `m2-fresh256` question repeats one. The direction of the dev change is not predicted.

Probe, best snapshot (job rows count "job key higher", home rows "home key higher"; raw `q·c`, first entry):

| Row group (rows) | claude-468 s5000 | claude-477 s5000 | v4 prediction |
|---|---|---|---|
| all job rows (512) | 432 | 139 | see rules |
| all home rows (512) | 405 | 499 | see rules |
| synonym job rows | counted at analysis | counted at analysis | see rules |

1. **Instrument first (L-007).** A number is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin, and the data file passes the v4 check in `run-dev.sh`;
   - the train report has the route, the copy pointer, 5,000 steps and both snapshots, and each snapshot is the file it names;
   - 0 GPU token, read and gate diffs; the client equals the replay on every scored row; the ablated gate is 0;
   - the laptop's M1 digest and replies equal Wick's. **No verdict line is quoted before that check** (as in claude-477);
   - for the probe: the claude-477 re-run equals claude-480's `s477.json` byte for byte.
2. **`CONTROLS_ZERO`, `DEV_ABOVE_52`, `TRUNK_ACK_SHORTCUT_GONE`:** as in claude-477's sheet, computed by the same script. `HOLDS_NEAR_468` is computed and reported; it is not this unit's question.
3. **Alignment readings (the owner's step 3), best snapshot, raw `q·c`, first entry. Checked in this order; exactly one applies** (FIT should-fix 1):
   - **A-4, collapsed:** home key higher on < 75% of all 512 home rows, whatever the job count. The key no longer keeps the home slot; reported as a negative.
   - Otherwise (home ≥ 75%), on the **headline synonym rows**: job rows whose wording contains "occupation" or "trade" and does not contain "work".
     - **A-1, flipped:** job key higher on ≥ 75% of them.
     - **A-2, partial:** job key higher on ≥ 50% and < 75%.
     - **A-3, not flipped:** job key higher on < 50%.
   - The baseline is claude-477 `s5000` (and claude-468 `s5000`) counted by the same script on the same rows; the REPORT gives the three side by side.
   - **"line of work" rows are counted separately and never decide the reading** (FIT should-fix 2): "work" is a v1–v3 word that v4 keeps ("I work as …"), so a flip there may still be the literal route. The probe script does not decode the sealed fact turns, so the split is by wording only.
   - The same readings are also given with unit-RMS keys; the raw reading is the headline, because the client reads raw.
   - **Limit (FIT nit 4):** in v4's ~500 `update` dialogs the gate checks the target (update) turn only; the stale first fact may share the question's noun. Named, not counted.
4. **The probe also gives replies on the four spent panels** (pairs / complete / `role_swapped`). They are development counts on spent panels, named as such, never a blind read.
5. **Whatever the result:** the REPORT gives the dev curve, the per-wording table, `best_snapshot` and the probe counts, and the unit stops. No blind panel, no variant, no second run.

## 5. Rival explanations and falsifiers

- **R1: zero overlap trains attribute keys (owner).** Supported by A-1 (or A-2) on the synonym rows. Falsified by A-3: with no literal route in training, the key still does not follow the query on unseen synonyms. Then the misalignment is not (only) the data's literal match, and the next suspect is the read itself (how the key is formed from the fact turn).
- **R2: dev pairs fall because `m2-fresh256` rewards the literal route v4 removed.** If `s5000` pairs fall under claude-477's 72 while A-1 or A-2 holds, the dev panel was measuring literal matching, and its number no longer predicts a blind read. If pairs fall and A-3 holds, v4 simply learned less.
- **R3: removing passages and `third` costs general copying.** Then P and Q (passage-style held-out sets) fall towards 0 at every snapshot, while recall-style rows hold. Named; P and Q are reported per snapshot.
- **R4: 48 attributes split the same 5,000 steps more thinly.** The job/home rows are then under-trained, not misaligned: A-3 together with a rising curve from `s2000` to `s5000`. If seen, it is reported as such, and no longer run is made in this unit.
- **R5: the probe's synonym set is small.** If the synonym job rows are fewer than 60, the A-readings are given with their row counts and called indicative only.
- **Abandon condition:** one run, one probe, then report and stop, whatever the curve.

## 6. Budget

- Wick only, $0, no pod (D94). GPU checked free before launch (`run-dev.sh` also refuses beside another GPU process or under 16 GB free).
- **Training:** one arm, 5,000 steps, about 2 h (claude-477: about 2 h 15 min on 590k tokens; v4 has 536k).
- **Scoring:** five files on three sets, about 20 minutes.
- **Probe:** two CPU runs (claude-477 re-run and the best snapshot) side by side, about 10 minutes (claude-480: 10 min 23 s).
- A completion watcher is armed for the training run.

## 7. What is committed

Committed: counts, shas, the train report, `summary.json`, `verdict.json`, `wording.json`, the probe summaries and per-wording counts, and the scripts. Never committed: the data file, any checkpoint, per-row replies, or any sealed literal.

TEST FITNESS: FIT (claude-481 non-author reviewers, fresh context, 2026-12-03. Round 1 at 519650ce: NOT FIT on two should-fix findings. Checked: run-dev.sh differs from claude-477's in exactly 8 hunks (the unit name, data env var, data pin and data check) and keeps every exit; the v4 overlap gate finds target fact turns from the answer's words, independently of the generator, and no violating dialog was found that passes it. Fixed: the A-readings are now ordered, exclusive and exhaustive, with a named baseline (should-fix 1); the headline synonym rows exclude "work" and "line of work" is counted separately (should-fix 2); all three snapshots are probed (nit 3); the update-dialog stale-fact limit is named (nit 4); the A-2 bounds are written as ≥ 50 and < 75 (nit 5). Round 2 at 9de74ff0: FIT. Checked: rule 3's order, bounds and baseline; probe/run.sh's join, count logic, pins, the fail-closed instrument check and its cross-check against probe480's own counts. Taken from round 2's nits: claude-480's outputs pinned from its committed reports.sha256, and claude-468's join cross-checked too. Left as is: the denominator for rows with no part-1 record is reported as `rows_without_both_facts` (0 in claude-480's run).)
