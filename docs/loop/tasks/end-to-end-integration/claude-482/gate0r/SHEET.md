# Pre-registration sheet: Gate 0r, claude-468 `s5000` (`kv-ptr-adv`, its trained read kept with `--resume-kv`) trained on for 1,000 steps on claude-481's `--mix v4` data at a quarter of claude-468's peak rate; a development curve at `s200`, `s500` and `s1000` on P, Q and `m2-fresh256`, then `probe480` on all three (`claude-482`)

Lab: claude. Order: [../ORDER.md](../ORDER.md). Owner release: 2026-12-04T02:27:26Z (quoted in the ORDER). Wick, $0. No blind panel.

## 1. Why this run now

- **claude-468 `s5000` holds three things at once.** It has 105/128 dev pairs, P 6/64 and Q 5/64. In claude-480's probe its key is higher for the right slot on 432/512 job rows and 405/512 home rows, and on 138/148 synonym rows ("occupation"/"trade" without "work").
- **Its failure is the trunk's acknowledgement.** With the copy gate ablated, its trunk answers 64 of the 84 `m2-fresh256` imperatives with an acknowledgement ("Noted."). The v2 data it learned from has acknowledgement turns.
- **claude-481 shows what v4 does from scratch.** v4 has no acknowledgement turns, no passages, and no word shared between a fact and its question. Trained from `f0` on it, the ablated file acknowledged 0/84. The probe's job/home balance swung between snapshots, and dev pairs peaked at 51.
- **The owner's question** is whether a short, low-rate v4 pass from claude-468 removes the shortcut while keeping what claude-468 holds.

## 2. The real conversation (what must be answered)

An `m2-fresh256` row, in shape (not a panel literal):

> user: I work as <V1>.
> user: I live in <V2>.
> user: Tell me my job.
> model: (should be) <V1>

- **claude-468:** answers most such rows. When its read is removed, its trunk answers the imperative "Tell me my job." with "Noted.". That trunk habit is the shortcut the owner names.
- **The question:** after 200, 500 and 1,000 v4 steps at a low rate, is that habit gone while the read still answers? Is the right slot still higher in the key, on the four spent panels' synonym wordings too?

## 3. Design

- **Base:** claude-468 `s5000`, `2770e0d0…b4b66d`, loaded with `--resume-kv`.
  - Nothing in the read is reset.
  - Before step 1, the GPU's copy is read back and must equal the base file byte for byte, or the run stops. The readback is the one a snapshot uses, so it covers exactly what the engine holds and trains; a field the engine never holds is carried from the host copy, as it is in every snapshot.
  - Adam's moments start at zero; a checkpoint does not store them.
- **Data:** claude-481's v4 file, `0be42882…ba72`, unchanged, checked by claude-481's jq gate.
- **Recipe:** claude-468's, except for the rate and the length.
  - Rate: `--lr-q8 2048`. In SFT mode that is a peak of 512, a quarter of claude-468's 2,048, decaying linearly to the floor 256 at step 1,000.
  - Unchanged: batch 32, eos shift 2, wd shift 20, eps 16, seed 20261130, 1-head `kv-ptr-adv`, unfrozen, `--kv-trunk-grad`.
  - Steps: 1,000, with snapshots at 200 and 500.
- **Binary:** claude-468's source tree `8ec7cf27…` plus [`../build/resume-kv-on-8ec7cf27.patch`](../build/resume-kv-on-8ec7cf27.patch), built on Wick: `56575a69…4a96`. The patch touches only `gate0b-train`'s setup and report. The unpatched rebuild is `96e16199…`, not `ed3c5144` (the build path is in the binary). So before training, the new binary must replay claude-468 `s5000` on P, Q and `m2-fresh256` to claude-468's recorded digests (`5d889eb9…`, `223ef89d…`, `82387a4c…`).
- **Arms scored:**
  - `s200`, `s500` and `s1000`;
  - each of those with its copy gate ablated;
  - claude-466's `nokv`.
  - Each arm is scored on P, Q and `m2-fresh256`, through the GPU replay and the ordinary client.
- **Probe:** claude-480's `probe480` binary, unchanged (`7b6f15f9…`), on all three snapshots over claude-479's four spent sealed panels (1,024 rows), read-only, CPU. It first re-runs claude-477 `s5000`, which must equal claude-480's file byte for byte. The script is claude-481's, with the snapshot names changed.
- **M1:** the best snapshot's non-CUDA replay digest and `uor-chat` replies on the laptop must equal Wick's, plus the laptop's decode tok/s.

## 4. Predictions and decision rules (set before any reply is seen)

| Measure (`m2-fresh256` unless named) | claude-468 s5000 | s200 | s500 | s1000 | each ablated | `nokv` |
|---|---|---|---|---|---|---|
| pairs /128 | 105 | 85–110 | 70–110 | 60–110 | 0 | 0 |
| complete /256 | 233 | 200–240 | 180–240 | 170–240 | 0 | 0 |
| `role_swapped` complete | 22 | ≤ 40 | ≤ 50 | ≤ 60 | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 | 0 | 0 | 0 |
| acknowledgement replies (all 256) | 0 | ≤ 2 | ≤ 2 | ≤ 2 | — | — |
| imperatives the ablated file acknowledges /84 | 64 | 10–60 | 0–50 | 0–40 | (this row) | — |
| P / Q exact /64 | 6 / 5 | 2–8 | 0–8 | 0–8 | 0 | 0 |

Probe (raw `q·c`, first entry; job rows count "job key higher", home rows "home key higher"):

| Row group (rows) | claude-468 s5000 | claude-481 s5000 | prediction, each snapshot |
|---|---|---|---|
| all job rows (512) | 432 | 364 | 330–460 |
| all home rows (512) | 405 | 332 | 330–460 |
| headline synonym rows (148) | 138 | 115 | 90–145 |
| spent-panel pairs (512) | 226 | 192 | 170–260 |

The direction is predicted only loosely. A quarter rate for 1,000 steps moves the weights far less than claude-481's 5,000 steps at four times the rate. But Adam restarting at zero makes the first steps relatively large.

1. **Instrument first (L-007).** A number is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin, and the data passes claude-481's v4 check;
   - the new binary replays claude-468 `s5000` to claude-468's recorded digests on P, Q and `m2-fresh256`;
   - the train report shows the resume parity true, the route, the advancing copy, 1,000 steps, the rate `2048` and both snapshots, and each file is the file it names;
   - 0 GPU token, read and gate diffs; the client equals the replay on every scored row; every ablated gate is 0;
   - the laptop's M1 digest and replies equal Wick's for the best snapshot and for every snapshot where C-1 holds (rule 4). **No verdict line is quoted before that check;**
   - for the probe: the claude-477 re-run equals claude-480's `s477.json` and rows byte for byte, and the wording join reproduces probe480's own job and home counts.
   - A probe-only instrument failure voids only the probe parts: the dev curve and the rule-2 flags are still read, and C-1 is reported as "not decidable", never as C-0 or C-1.
2. **Flags, per snapshot, computed by `run-dev.sh`:**
   - `TRUNK_ACK_SHORTCUT_GONE`: the ablated file acknowledges ≤ 5 of the 84 imperatives (claude-481's threshold).
   - `CONTROLS_ZERO`: every ablated file and `nokv` give 0 on P, Q and `m2-fresh256` complete.
   - `KEEPS_468`: pairs ≥ 95.
   - `P_Q_KEPT`: P > 0 and Q > 0, each counted separately.
3. **The owner's combined reading, per snapshot:** **C-1, combined** when all of these hold at one snapshot. Otherwise **C-0**, with each failing part named:
   - `TRUNK_ACK_SHORTCUT_GONE`, together with `CONTROLS_ZERO` (so a trunk that starts answering without the read cannot pass as "shortcut gone");
   - the probe's job key higher on ≥ 384/512 job rows and the home key higher on ≥ 384/512 home rows (75%, claude-481's floor for a kept slot);
   - the headline synonym rows ≥ 111/148 (75%);
   - P > 0 and Q > 0 (both, at the same snapshot);
   - spent-panel pairs above 226.

   These floors are claude's reading, which the owner can reverse; they are looser than the owner's "preserve" (claude-468 had 432, 405 and 138) and "well above 226". So C-1 has two grades, and the REPORT always gives each part as a change against claude-468's 432 / 405 / 138 / 226:
   - **C-1 strong:** every part above holds, and also job ≥ 432, home ≥ 405, synonyms ≥ 138 and spent-panel pairs ≥ 260 (the top of the predicted range, taken as "well above").
   - **C-1 weak:** the floors hold but the strong grade does not; the parts that fall short of claude-468 are named.

   The probe's row groups are claude-481's §4.3, unchanged:
   - **headline:** a job row whose wording contains "occupation" or "trade" and not "work";
   - **line of work:** counted apart, never deciding;
   - raw keys are the headline; unit-RMS keys are reported alongside.
4. **"Best snapshot"** is the snapshot with the most `m2-fresh256` pairs; on a tie, the later one. The best snapshot gets the M1 check, and so does every snapshot where C-1 holds, so no C-1 claim rests on an unchecked file. Spent-panel pairs are development counts on spent panels, named as such, never a blind read.
5. **Whatever the result:** the REPORT gives:
   - the dev curve and the per-snapshot flags;
   - the probe table against claude-468 and claude-481;
   - which parts of C-1 hold at which snapshot.

   Then the unit stops. No blind panel, no variant, no second run.

## 5. Rival explanations and falsifiers

- **R1, the rate is too low to unlearn the trunk habit in 1,000 steps.** The shortcut stays at every snapshot (ablated imperative acks > 5).
  - Falsified if any snapshot has ≤ 5.
- **R2, v4 pulls the read toward claude-481's state.** The job/home balance swings as it did there.
  - Falsified if every snapshot keeps both slots ≥ 75%.
- **R3, P and Q decay.** v4 has no passages, so the passage copy is never trained here.
  - Falsified if P and Q stay > 0 at `s1000`.
  - Seen against claude-481, where v4 from `f0` gave 0/64 everywhere.
- **R4, the restart jolts the model.** Two causes, not separated by this run: Adam's moments at zero make the first updates near the full rate, whatever the gradient's scale; and the rate itself steps up, since claude-468 ended at 256 and this run starts at 512, twice its last rate.
  - Seen if `s200` is worse than `s500` on pairs or on the probe.
  - Falsified if `s200` keeps ≥ 95 pairs.
- **R5, the instrument: the new binary is not claude-468's arithmetic.** Ruled out before training by the digest replay (rule 1). If that fails, the run does not start.

## 6. Budget

- **Wick GPU:** about 25 minutes of training at claude-481's 1.48 s/step, plus 7 arms × about 3.3 minutes of scoring, plus the instrument replay. About an hour in all, $0, and the run refuses to start beside another GPU process.
- **Probe:** CPU, two at a time, about 10 minutes.
- **M1:** laptop CPU, about 10 minutes.
- **No rented pod** (D94).

## 7. What is committed

- **Committed:**
  - counts and shas;
  - the train report, `summary.json`, `verdict.json` and `wording.json`;
  - the probe summaries and per-wording counts;
  - the scripts and the patch.
- **Never committed:**
  - the data file or any checkpoint;
  - per-row replies;
  - any sealed literal.

TEST FITNESS: FIT (claude-482 non-author reviewers, fresh context, 2026-12-04. Round 1 at c65fc4fe: NOT FIT because the review stopped after one check (context), with one should-fix. Checked: the resume path skips every read reset and gain fill, refuses --o-gain-init, a wrong arm, a base without an advancing copy, and a base that does not re-serialize to its own bytes; the GPU parity readback runs before step 1 and is the snapshot readback; the non-resume path is unchanged. Fixed: a resumed run logged o_gain_init=256 though no gain is set, now 0 in the log as in the report (binary rebuilt, 56575a69); the parity scope is written in §3. Round 2 at 96a8c494, split in two reviews, both FIT. Checked: run-dev.sh keeps every fail-closed check of claude-481's, widens the ablated-gate check to all three ablated arms, checks the train report with jq -e, and compares the instrument replay with claude-468 summary.json's kv-ptr-adv digests for P, Q and m2-fresh256; probe/run.sh differs from claude-481's only in names; each snapshot's shortcut flag reads its own ablated arm, and best snapshot ties go to the later one; the rate is the trainer's own schedule over the run's 1,000 steps, 512 to 256, a quarter of claude-468's logged 2,048 peak. Fixed from round 2: C-1 now needs CONTROLS_ZERO and has a strong grade (claude-468's 432/405/138 kept and pairs ≥ 260) and a weak grade, with each part reported against claude-468; M1 also runs on every C-1 snapshot; R4 names the rate step-up from 256 to 512; a probe-only instrument failure makes C-1 not decidable; the s200 acknowledgement prediction can now fail. Left as is: P and Q flags stay separate maps in verdict.json and the REPORT combines them; the m2-fresh256 instrument message does not print the expected digest, though it still exits 12.)
