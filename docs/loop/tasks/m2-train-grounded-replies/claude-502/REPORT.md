# claude-502 REPORT — bet 4, step 3: pair read over every position (no write gate) [claude]

**Outcome: KILL on the registered pre-read training gate (underfit on A3 TRAIN). H2 block 1 and strict panel `strict-fresh-20261205c` were never opened; both stay sealed and unspent.** Headline (blind M2 complete correct replies) unchanged: 21/128, bar 52/128. This unit was never going to move it.

## Negatives first
1. **Pre-read gate failed on both seeds**, on the first and only run of the registered recipe (code 5c1f03ce4, A3 frames from the frozen Stage 2 snapshot `c35f974e…dba1a`). The gate was slot-correct with the frozen tau at least 80% on A3 TRAIN **and** A3 validation.

| slot-correct, real items | seed 1 | seed 2 | gate |
|---|---|---|---|
| A3 TRAIN, frozen tau | 3600/5000 (72.0%) | 3467/5000 (69.3%) | 80%: **fail** |
| A3 validation, frozen tau | 967/1200 (80.6%) | 990/1200 (82.5%) | 80%: met |
| A3 TRAIN, rejection off | 3747/5000 | 3671/5000 | not a gate |
| A3 validation, rejection off | 984/1200 | 1014/1200 | not a gate |

2. **The validation numbers are optimistic and must not be read as a near pass.** The model was selected on the same validation set (best of 35 and 43 scored states, counting the start and the end), as the ORDER said in advance. The last logged states (sweeps 800 and 1000) score 947/1200 and 964/1200 with rejection off, before tau is applied: seed 1 under 80%, seed 2 just above.
3. **No-source rejection is weak**: 63/150 and 75/150 of validation no-source items rejected. The registered control needs a lower bound of 80%. My inference, not a measurement: at this rate the control would also have failed on H2.
4. **Training stalled early.** Validation reached 856/1200 and 743/1200 by sweep 25 and peaked at 984 and 1014; patience ended the runs at sweeps 824 and 1024 of 4000. The key loss fell from about 2.7e8 to about 0.8e8 to 1.0e8 and stayed there.
5. **No held-out evidence exists for this unit.** Every number here is A3: this unit's own generator, the same 24 clause frames and 10 question frames in training and validation, disjoint identities. Rows R0, ones, R2, R3, R4, the four controls and the label strip exist and pass on planted data (11 unit tests) but were **never run on real frames**.
6. **My first guess at the cause was wrong.** I told the coordinator, before looking, that TRAIN might sit below validation because more TRAIN names share a final token. The breakdown says the opposite: items whose asked name shares its final token with another actor are, if anything, easier (seed 1 TRAIN 1208/1527 against 2539/3473).

## Where it fails (A3 only; diagnosis written after the gate failed, not a registered row)
`slot3 breakdown`, rejection off, real items (`evidence/breakdown-seed*-{train,val}.json`):
| | seed 1 TRAIN | seed 1 val | seed 2 TRAIN | seed 2 val |
|---|---|---|---|---|
| read lands on a position that is not a name-end | 1084 | 157 | 1182 | 135 |
| read lands on another actor's name-end | 52 | 8 | 29 | 4 |
| asked name-end found, wrong payload | 117 | 51 | 118 | 47 |
| query position is the question's name-end | 3322/5000 | 976/1200 | 3244/5000 | 969/1200 |
| correct when the query position is right | 3121/3322 | 905/976 | 3061/3244 | 909/969 |
| correct when it is wrong | 626/1678 | 79/224 | 610/1756 | 105/231 |
| first-written actor asked (index 0) | 1650/2500 | 458/600 | 1614/2500 | 486/600 |
| later actors asked (index 1 to 4) | 2097/2500 | 526/600 | 2057/2500 | 528/600 |
| correct answers rejected by tau | 147 | 17 | 204 | 24 |

With the true positions given (row R0's rule, validation, selected state) the same masks score 1110/1200 and 1111/1200, and the pointer finds the value at true name-ends 3974/4192 and 3962/4192.

Reading (mine, from these counts only): the dominant failure is still **localisation**. On TRAIN 22 to 24% of reads (validation 11 to 13%) select a pair in which the passage position is not a name-end at all; confusing one actor with another is rare (under 1.1%). When the selected question position is the question's name-end the answer is right 92.7 to 94.4% of the time. The loss is concentrated on the first-written actor (TRAIN 65 to 66% against 82 to 84% for later actors). Compared with claude-501 the gate-free read does localise most items without being told positions (validation slot is the asked name-end on 956 and 954 of 1200, against a shut gate in claude-501), but not enough, and it fits its own training set worse than its validation set.

## Rival explanations not excluded
- **Why TRAIN is below validation is not established.** Candidates: selection on validation favours states that suit the 24 or so validation identities; TRAIN has about four times as many identities for the same 64-entry ternary masks (23 to 27 non-zero entries in each of the key and query masks), so it may simply be a capacity limit that validation's smaller identity set hides; or the generator's split differs in some way I did not measure. None was tested.
- **The query-position and first-actor effects are confounded.** The pair is chosen jointly, so a poor passage key for the first-written name (its state has little left context, close to the role prefix) also moves the selected question position. The breakdown cannot say which side fails.
- **The optimiser may be the limit, not the information**: one best single-entry move per sweep on a 512-item minibatch. A different integer optimiser was not tried and, under the kill rule, will not be tried in this unit.
- The R0 and pointer numbers are on the unit's own frames and may be frame memorisation; only H2 could say, and it was not read.

## What ran
- ORDER pre-registered (e4a69ec4e), fresh-context red team "FIX then GO", fixes applied before A3 was generated (both land in commit 5c1f03ce4, so git alone cannot show the order): selection only at sweeps divisible by 25 with ties to the earlier state, strict denominator fixed at 24 in code, ones row with rejection off, `frozen.json` written by the trainer, load-path label-strip test, five mid-clause-name frames.
- A3 TRAIN 5625 items (5000 real, 625 no-source), validation 1350 (1200, 150); hashes registered before training (`evidence/a3-SHA256SUMS`) and reproduced on Wick. Frames extracted twice per set with the unchanged claude-501 extractor, 0 dropped (`evidence/a3-*-manifest.json`, one manifest per set). The hash match on Wick and the byte-identity of the two extractions were reported by the run session and are not recorded in an evidence file.
- Training: registered recipe, seeds 1 and 2, Wick CPU (`evidence/seed*/{frozen.json,params.json,train.log}`); wall times of 402 s and 292 s were reported by the run session, not recorded in a file.
- `slot3` unit tests 11/11 in the cloud container and on Wick at 5c1f03ce4 (no log file committed).
- Real items contributing no key loss (asked name not found exactly once in the question segment): validation 0 (`frozen.json`); the TRAIN count was not recorded.

## Deviations and disclosures
1. `evidence/seed*/frozen.json` exists although nothing was frozen for a read: the trainer writes it unconditionally and it records `preread_gate_80: false`. No sealed text was read or committed.
2. `slot3 breakdown` was written and run after the gate failed (78986ef1b), on A3 only. It changes no registered path.
3. A unit-test fixture was enlarged (synthetic set 360 to 720 passages) during the red-team fixes, before any real data: with 30 no-source validation items a lower bound of 80% needs 29/30, and the fixture scored 28/30 (93%) after the selection-rule fix. The assertion was not changed; the rate at 60 items is 56/60.
4. PR #4546 was opened stacked on claude-501's branch; that PR (#4541) has since merged and main was merged into this branch.
5. Outputs on Wick were committed by the device-side session of this thread, whose commits carry its own co-author line.
6. I acted on the coordinator's relay of the assignment and rulings (5 Dec 21:10Z), not on Casey's own words.
7. Training details in the code that the ORDER does not state: the start state is also scored on validation and can be selected (it was not); each minibatch is drawn with replacement from a stream seeded `splitmix(seed*104729+7)`.
8. Banned-term grep over the unit folder matches only the ORDER's rule text.

## Decision and recommendation
KILL, by the registered rule; no third variant (coordinator ruling, 5 Dec 21:10Z). H2 block 1 (`811172e0…facfa`) and strict panel c (`d3d0b7c1…5a2c`) remain sealed for whichever unit comes next.

Three units in a row on this frozen trunk (claude-496, 501, 502) fail at the same place: a ternary mask on single frames keys the right slot when told where names end and cannot find those places reliably itself. My recommendation, for the coordinator and the owner (CHARTER 4.1), is not to spend another unit on read-side masks over this snapshot. The useful next question is on the trunk side: whether a trunk trained further, or trained with a geometric signal that marks name-ends, makes the localisation separable, measured first with a cheap label-given probe on A3 frames (first-written against later actors) before any new read is registered.
