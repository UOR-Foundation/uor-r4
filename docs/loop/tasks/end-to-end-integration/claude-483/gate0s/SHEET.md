# Pre-registration sheet: Gate 0s, claude-468 `s5000` (`kv-ptr-adv`, its trained read kept with `--resume-kv`) trained on for 200 steps on claude-477's `v2-noack` data at a flat rate of 256, half of claude-482's peak; a dense development curve at `s25`, `s50`, `s100`, `s150` and `s200` on P, Q and `m2-fresh256`, then `probe480` on all five (`claude-483`)

Lab: claude. Order: [../ORDER.md](../ORDER.md). Owner release: 2026-12-04T04:28:56Z (quoted in the ORDER). Wick, $0. No blind panel.

## 1. Why this run now

- **claude-482 `s200` came close on v4.** It had 105/128 dev pairs, 0/84 ablated acknowledgements, and 287/512 spent-panel pairs.
- **It failed on two counts, both traced to v4:**
  - home fell from claude-468's 405 to 333, and spent `role_swapped` rose to 225/771 (29.2%), above a quarter;
  - P/Q fell to 0/0, because v4 has no passages.
- **claude-477's `v2-noack` file has neither problem by construction.** It has 0 acknowledgement turns, and it keeps passages.
  - Trained from `f0`, it gave P/Q 12/10 and 0 ablated acknowledgements.
  - But its read leaned to home: job 139 and home 499 on the probe.
- **The owner's question:** do a few low-rate `v2-noack` steps from claude-468 remove the trunk shortcut while keeping home, P/Q and the spent-panel gain? Where between step 0 and step 200 is the best point?

## 2. The real conversation (what must be answered)

An `m2-fresh256` row, in shape (not a panel literal):

> user: I work as <V1>.
> user: I live in <V2>.
> user: Tell me my job.
> model: (should be) <V1>

- **claude-468:** answers most such rows. With its read ablated, its trunk answers 64 of the 84 imperatives with "Noted.". That is the shortcut.
- **claude-482:** removed that habit by `s200`, but its read began choosing the job slot for home questions.
- **The question:** at 25, 50, 100, 150 and 200 `v2-noack` steps, is the habit gone, and are all of these still true?
  - both slots stay higher in the key for their own questions;
  - passages are still copied;
  - spent-panel pairs stay above 250, with `role_swapped` at most a quarter of complete answers.

## 3. Design

- **Base:** claude-468 `s5000`, `2770e0d0…b4b66d`, loaded with `--resume-kv`, exactly as claude-482.
  - The GPU's copy is read back before step 1 and must equal the base bytes.
  - Adam's moments start at zero.
- **Data:** claude-477's `v2-noack` file, `0a3fdf87…5fe`, unchanged. It is checked by jq:
  - unit `claude-477`, mix `v2-noack`;
  - `v2_noack_ack_turns == 0`, and no `ack` kind.
- **Binary:** claude-482's, `56575a69…4a96`, unchanged. Its instrument replay of claude-468 `s5000` must reproduce claude-468's digests on P, Q and `m2-fresh256` (`5d889eb9…`, `223ef89d…`, `82387a4c…`), as in claude-482.
- **Recipe:** claude-482's command, except for the rate, the length and the snapshots.
  - Rate: `--lr-q8 1024`. In SFT mode the schedule's peak is `max(1024 >> 2, 256) = 256`, and its floor is `min(256, peak) = 256`. So the rate is a flat 256 at every step:
    - half of claude-482's peak of 512;
    - equal to claude-468's last rate.
    - The train report's curve must show 256 at every logged step.
  - Length: 200 steps, snapshots at 25, 50, 100 and 150; the final file is `s200`.
  - Unchanged: batch 32, eos shift 2, wd shift 20, eps 16, seed 20261130, 1-head `kv-ptr-adv`, unfrozen, `--kv-trunk-grad`.
- **Arms scored:**
  - the five snapshots;
  - each of them with its copy gate ablated;
  - claude-466's `nokv`.
  - That is 11 arms, each on P, Q and `m2-fresh256`, through the GPU replay and the ordinary client.
- **Probe:** claude-480's `probe480` binary, unchanged (`7b6f15f9…`), on the five snapshots over claude-479's four spent sealed panels (1,024 rows), read-only, CPU.
  - It first re-runs claude-477 `s5000`, which must equal claude-480's file byte for byte.
  - The script is claude-482's, with five snapshots.
- **Bar:** `bar.sh` computes the owner's bar per snapshot from `verdict.json` and the probe files.
- **M1:** laptop replay digest and `uor-chat` replies equal Wick's, for the best snapshot and for every snapshot that clears the bar.

## 4. Predictions and decision rules (set before any reply is seen)

| Measure (`m2-fresh256` unless named) | claude-468 s5000 | s25 | s50 | s100 | s150 | s200 | each ablated | `nokv` |
|---|---|---|---|---|---|---|---|---|
| pairs /128 | 105 | 95–112 | 92–112 | 90–112 | 88–112 | 88–112 | 0 | 0 |
| `role_swapped` complete | 22 | ≤ 30 | ≤ 35 | ≤ 40 | ≤ 40 | ≤ 40 | 0 | 0 |
| imperatives the ablated file acknowledges /84 | 64 | 5–64 | 0–50 | 0–30 | 0–20 | 0–20 | (this row) | — |
| P / Q exact /64 | 6 / 5 | 3–10 | 3–12 | 3–14 | 3–14 | 3–14 | 0 | 0 |

Probe (raw `q·c`, first entry; job rows count "job key higher", home rows "home key higher"):

| Row group (rows) | claude-468 s5000 | claude-482 s200 | claude-477 s5000 | prediction, each snapshot |
|---|---|---|---|---|
| all job rows (512) | 432 | 459 | 139 | 360–460 |
| all home rows (512) | 405 | 333 | 499 | 390–480 |
| headline synonym rows (148) | 138 | 134 | 3 | 110–145 |
| spent-panel pairs (512) | 226 | 287 | 104 | 210–290 |
| spent `role_swapped` / complete | 106 / 689 | 225 / 771 | 344 / 577 | ≤ 25% |

The direction is predicted only loosely.
- The rate is half claude-482's.
- The data pulls toward home where v4 pulled toward job (R2).
- Adam restarting at zero makes the first steps large relative to the gradient (R4).

1. **Instrument first (L-007).** A number is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin, and the data passes the `v2-noack` check;
   - the binary replays claude-468 `s5000` to claude-468's recorded digests;
   - the train report shows the resume parity true, 200 steps, `lr_q8_init` 1024, rate 256 at every logged step, and snapshots at exactly 25, 50, 100 and 150;
   - 0 GPU token, read and gate diffs; the client equals the replay on every scored row; every ablated gate is 0;
   - the probe's claude-477 re-run equals claude-480's `s477.json` byte for byte;
   - M1 equals Wick for each snapshot named in rule 4. **No bar line is quoted for a snapshot before its M1 check.**
   - A probe-only instrument failure voids only the probe parts. The dev curve and flags are still read, and the bar is reported as "not decidable".
2. **Flags, per snapshot, computed by `run-dev.sh`:**
   - `TRUNK_ACK_SHORTCUT_GONE`: ≤ 5 of the 84 imperatives acknowledged by that snapshot's ablated file;
   - `CONTROLS_ZERO`: every ablated file and `nokv` give 0 on P, Q and `m2-fresh256` complete;
   - `P_AND_Q_KEPT`: P > 0 and Q > 0.
3. **The owner's bar, per snapshot, computed by `bar.sh`.** A snapshot **clears the bar** only when all of these hold at once:
   - job key higher on ≥ 384/512 job rows;
   - home key higher on ≥ 384/512 home rows;
   - headline synonym rows ≥ 120/148;
   - spent-panel `role_swapped` × 4 ≤ spent-panel complete (part 2, raw, all 512 pairs);
   - `TRUNK_ACK_SHORTCUT_GONE` together with `CONTROLS_ZERO`;
   - P > 0 and Q > 0;
   - spent-panel pairs > 250/512.

   Otherwise each failing part is named.

   Readings of the owner's words, claude's, reversible by the owner:
   - "TRUNK_ACK_SHORTCUT_GONE = true" is read with `CONTROLS_ZERO`, as in claude-482, so a trunk that answers without its read cannot pass;
   - the job, home and synonym counts are probe480's raw `q·c`, first entry, as in claude-480 to claude-482;
   - "spent pairs" and `role_swapped` / complete are probe480's part 2 totals over the four spent panels.
4. **"Best snapshot":**
   - The best snapshot is the one that clears the bar. If several clear it, it is the one with the most spent-panel pairs, then the most dev pairs, then the later one.
   - If none clears it, the best snapshot is the one with the most dev pairs, the later one on a tie, as in claude-482.
   - M1 runs on the best snapshot and on every snapshot that clears the bar.
   - Spent-panel counts are development counts on spent panels, named as such, never a blind read.
5. **Whatever the result:**
   - the REPORT gives the curve, the flags, the probe table and the bar per snapshot;
   - then the unit stops;
   - if a snapshot clears the bar, the REPORT names it for the owner's blind panel; claude draws no panel.
   - No variant, no second run.

## 5. Rival explanations and falsifiers

- **R1, the shortcut needs more than 200 steps at rate 256.** No snapshot reaches ≤ 5 ablated acknowledgements.
  - Falsified if any snapshot has ≤ 5.
  - claude-482 reached 0 by `s200` at twice the rate.
- **R2, `v2-noack` pulls the read toward home.** claude-477 from `f0` ended at job 139 / home 499. The mirror of claude-482's swing: job falls below 384 while home rises.
  - Falsified if every snapshot keeps job ≥ 384.
- **R3, passages keep P/Q, but the gain on spent panels fades.** Spent-panel pairs fall back toward claude-468's 226.
  - Falsified if any snapshot has > 250.
  - claude-482's gain came from v4's zero-overlap data, which this run does not use.
- **R4, the restart jolts the model.** Adam's moments at zero make the first updates large whatever the gradient's scale.
  - Seen if `s25` or `s50` is worse than `s100` on dev pairs or the probe.
  - Falsified if `s25` keeps ≥ 95 dev pairs and both slots ≥ 384.
- **R5, the instrument.** Ruled out before training by the digest replay and the parity readback (rule 1). If either fails, the run does not start.

## 6. Budget

- **Wick GPU:** about 5 minutes of training at about 1.5 s/step, plus 11 arms × about 3.3 minutes of scoring, plus the instrument replay. About 45 minutes in all, $0. The run refuses to start beside another GPU process.
- **Probe:** CPU, two at a time, about 15 minutes.
- **M1:** laptop CPU, about 5 minutes a snapshot.
- **No rented pod** (D94).

## 7. What is committed

- **Committed:**
  - counts and shas;
  - the train report, `summary.json`, `verdict.json` and `wording.json`;
  - the probe summaries and per-wording counts;
  - `bar.json` and the scripts.
- **Never committed:**
  - the data file or any checkpoint;
  - per-row replies;
  - any sealed literal.

TEST FITNESS: FIT (claude-483 non-author reviewers, fresh context, 2026-12-04, two reviews at cb44a2a2, both FIT, no must-fix. Review A, gate0s/run-dev.sh against claude-482's: every change is one the owner's message or §3 names (data pin and claude-477's own jq check byte for byte, --resume-kv --steps 200 --lr-q8 1024 --snapshot-at 25,50,100,150, report checks for steps, rate init, snapshot steps and a flat 256 on every curve entry, five ablated arms, 11 arms); no fail-closed check dropped; schedule_lr_q8_v4 gives a flat 256 at 1024; each snapshot's shortcut flag reads its own ablated arm; the instrument replay exits 12 before training. Its should-fix on the curve field name was checked against claude-482's committed train report (.curve[].lr_q8). KEEPS_468 is not a rule here. Review B, probe/bar.sh, probe/run.sh and §4: the seven parts match the owner's words and directions, 4*role_swapped <= complete is exact, the CONTROLS_ZERO reading is disclosed, the best-snapshot rule matches rule 4, run.sh differs from claude-482's only in snapshot names and count with the claude-477 instrument kept. Fixed from review B: bar.sh now also refuses a non-boolean shortcut flag or CONTROLS_ZERO and a missing dev-pairs count. Review B stopped at its context mark before reading rule 5 in full.)
