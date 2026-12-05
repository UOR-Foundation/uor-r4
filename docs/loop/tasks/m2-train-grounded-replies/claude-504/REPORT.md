# claude-504 REPORT — punctuation-anchored slots: write at the full stop, read at the question mark [claude]

**Verdict: KILL at the pre-read training gate, both seeds.** The trained read is near the chance level on its own training data (seed 1 at chance, seed 2 about 4 points above it for picking the sentence). Nothing sealed was opened: H2 block 1 and strict panel `strict-fresh-20261205c` stay sealed and unspent. Headline (blind M2 complete correct replies) unchanged: 21/128, bar 52/128. Per the ORDER, the frozen-trunk anchored read is closed; there is no variant and no rerun.

## Negatives first
1. **The gate (80% slot-correct with the frozen tau on A3 TRAIN and on A3 validation, both seeds) is missed by more than 50 points** (`evidence/seed*/frozen.json`, code 9aebaa76a, one run per seed).

| | A3 TRAIN real (5000) | A3 validation real (1200) | validation, rejection off | no-source rejected (150) |
|---|---|---|---|---|
| seed 1 | 1140 (22.8%) | 293 (24.4%) | 295 (24.6%) | 0 |
| seed 2 | 1285 (25.7%) | 339 (28.3%) | 339 (28.3%) | 0 |

   These counts need the sentence and the value both right. For the sentence alone (the count that compares with chance): validation 328/1200 (27.3%) and 368/1200 (30.7%) against 26.1% for one full stop at random; TRAIN 1301/5000 (26.0%) and 1438/5000 (28.8%) against 26.5% (sentence counts are 'right' plus 'asked sentence, wrong value' in the breakdown files; chance is `chance_bp` in the probe files). Seed 1 is at chance and seed 2 about 2 to 5 points above it.
2. **Told which full stops belong to facts, the read is still near chance.** With candidates restricted to the true fact anchors (R0 on validation, rejection off, sentence and value both right), 367/1200 (30.6%) and 381/1200 (31.8%). Picking a fact anchor at random gives the right sentence 31.9% of the time (from the actor counts in `breakdown-seed*-val.json`: 284, 306, 344, 266 items with 2 to 5 actors), and about 28% once the 88% pointer is applied. So removing the filler sentences does not rescue it; the key and query masks learned little about which sentence is asked about.
3. **Where the reads go** (validation, rejection off, `breakdown-seed*-val.json`): another actor's full stop 657 and 688; the full stop of a sentence with no fact 215 and 144; the asked sentence with the wrong value 33 and 29; right 295 and 339. TRAIN has the same shape (2770/929/161/1140 and 2889/673/153/1285).
4. **Training did not move it.** Seed 1 validation was 276/1200 at sweep 25 and peaked at 295 at sweep 100; seed 2 was 269 at sweep 25 and peaked at 339 at sweep 125. Both then stopped on patience (sweeps 699 and 724). The logged minibatch key loss stays between about 164 and 172 million after sweep 0 on both seeds (`train.log`).
5. **The reported-only probe does not find the asked sentence at the anchors either** (`evidence/probe-seed*.json`; per-coordinate weighted integer distance, 192 integer weights, fit on TRAIN):

| | validation sentence right (lower, upper 95%) | first-written actor asked | later actor asked | TRAIN sentence right | plain L1, no fit | chance |
|---|---|---|---|---|---|---|
| seed 1 | 424/1200, 35.3% (32.7, 38.1) | 291/600 (48.5%) | 133/600 (22.2%) | 1889/5000 (37.8%) | 354/1200 (29.5%) | 26.1% |
| seed 2 | 415/1200, 34.6% (31.9, 37.3) | 287/600 (47.8%) | 128/600 (21.3%) | 1898/5000 (38.0%) | 354/1200 (29.5%) | 26.1% |

   The registered reading rule applies: the validation lower bound is far under 90%, so the result is "**not recoverable at the anchors by a per-coordinate integer distance with this probe**". The probe does not fit its own training data (38%), so this is not a generalisation gap. Its gain over chance is concentrated on first-written actors while later actors fall below chance, which looks like a preference for the first-written fact's anchor more than actor identity; I did not test that reading, and chance for later actors alone was not computed.
6. **What this does not show.** It does not show the actor's identity is absent from the full-stop or question-mark state. A code spread across coordinates, or a nonlinear one, was not tested: the charter rules out the dense bilinear probe that would test the first, and the red team had me remove it before the run. It is also one generator (A3) and one snapshot.
7. **Joined wordings (reported only, as the coordinator's guard asked;** `evidence/joined-seed*.json`, 400 real items per wording, rejection off). With the read at chance on the plain wording these rows cannot measure a drop from joining; they are given for the record.

| wording | answer right, seed 1 / seed 2 | asked sentence picked, seed 1 / seed 2 | gold value inside the anchor's window | asked fact has no closing full stop |
|---|---|---|---|---|
| two facts joined by ", and" | 52 (13.0%) / 66 (16.5%) | 135 / 147 | 200/400 | 0 |
| three facts comma-joined | 69 (17.3%) / 84 (21.0%) | 192 / 214 | 200/400 | 0 |
| last fact runs into the question | 50 (12.5%) / 70 (17.5%) | 59 / 88 | 200/400 | 200 |

   One structural fact stands whatever the read does: with this window (back from the full stop to the previous full stop, at most 12 positions), 200 of 400 asked values per A3J wording are out of reach even with a perfect key (outside the window, or with no anchor at all). A longer window or a per-clause anchor was not tried.

## What held
- The pointer still works from a true anchor: looking back from each fact's own full stop it finds the value 3696/4192 (88.2%) and 3680/4192 (87.8%) of the time on validation (`diag_selected_val`). That is lower than from the name-end in claude-502 (3974/4192 and 3962/4192, 94.8% and 94.5%).
- Process: the A3J items hash in `evidence/a3j-manifest.json` equals the registered one. That the A3 frames matched the claude-502 manifests, that A3J was extracted twice with identical hashes, and the 13/13 on Wick are the device-side session's report; no evidence file records them (`slot4 train` does not assert input hashes, unlike claude-503's probe).

## Reading (mine)
Across five units the picture is now two-sided. At the **name-end** the state keys the right slot when the position is given (92 to 98%) but the position cannot be found (claude-501, 502, 503). At **positions that can be found** (full stop, question mark) a per-coordinate integer distance tells the asked sentence from the others only weakly (35% against 26% chance with labels given; this unit). For the two anchor choices tested on this frozen snapshot, where the identity is readable is not locatable, and where it is locatable these reads barely recover it. This agrees with the earlier program finding that identity sits at name-end frames and not at the answer position. All of it is on generators A2 and A3; none has held-out support, and H2 and panel c were never spent.

## What ran
- ORDER pre-registered (e382fd631) with the coordinator's guard: the joined-wording check and the free-text statement.
- Fresh-context red team, FIX then GO; fixes applied before any frame was read (9aebaa76a) and listed in the ORDER.
- On Wick CPU: A3J generated and extracted twice (43 s each), seeds 1 and 2 trained once each (25 s each, 4 pinned cores), then probe, joined and breakdown. Evidence commit cbe586083.

## Deviations and disclosures
1. The probe was changed after the first ORDER and before any run: the bilinear form was a dense product under CHARTER 3.3 and was replaced by the per-coordinate distance. This makes the probe weaker than first registered; negative 6 says what it leaves open.
2. Control 2's chance level, the one-full-stop split and the joined window count were added at the red team; none was exercised because no sealed read happened.
3. As in claude-502, the trainer also scores the final state when training stops (sweeps 699 and 724, not divisible by 25). It did not change the selected state's gate outcome.
4. `frozen.json` records the code commit as the 12-character prefix `9aebaa76ac85`.
5. The run was launched and committed by the device-side session of this thread (its commit carries its own co-author line). Wall times and the 13/13 on Wick are its report, not recorded in a file. Wick was heavily loaded by other work; the run used idle cores.
6. The comparison "picking a fact anchor at random gives 31.9%" is my arithmetic from the breakdown files, not a program output.
7. The strict converter for panel c was not written, because the gate failed before it was needed. `docs/program/panels.md` is unchanged: no panel was read.
8. I acted on the coordinator's relay (5 Dec 22:09Z), not on Casey's own words. The branch is stacked on #4546 and #4549.
9. The breakdown rows (negative 3) are a diagnosis, not a registered row. The `breakdown` function was carried over from claude-502's `slot3` with its comment ("written after the pre-read gate failed"), which was true there; here it existed before the run (e382fd631) and was not changed after it. The probe's TRAIN first-written and later split is in the probe files and not in the table above (seed 1: 1284/2500 and 605/2500).
10. The ORDER's red-team section gave the time as about 22:50Z; the red team actually returned at about 22:15Z and its fixes were committed at 22:22Z, before the run at 22:45Z. The ORDER line is corrected in the same commit as this report's review fixes.
11. Fresh-context review of this report: PASS WITH FIXES; the fixes are applied (sentence-versus-answer chance comparison, R0 wording, training peak sweeps, narrower joined and cross-unit claims, the process items above).
12. Banned-term grep over the unit folder matches only rule text in the ORDER.

## Decision
KILL. The frozen-trunk anchored read is closed. Per the ORDER the next step in the tree is trunk training toward these anchors on a pod (pivot option 1, Unit C); it needs its own ORDER, a cost estimate and notice before any spend, and I am taking it to the coordinator with the numbers above together with the alternative of closing slot addressing on this trunk (pivot option 3, the owner's call under CHARTER 4.1).
