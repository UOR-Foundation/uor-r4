# claude-501 REPORT — bet 4, step 2: write-time slots keyed from the name-end state [claude]

**Outcome: KILL on the registered pre-read training gate. H2 was never opened and stays sealed and unspent. The strict panel was never requested for scoring.** Headline (blind M2 complete correct replies) unchanged: 21/128, bar 52/128. This unit was never going to move it.

## Negatives first
1. **Pre-read gate failed on both seeds** (first and only run of the registered recipe, A2 frames from the frozen Stage 2 snapshot `c35f974e…dba1a`). Slot-correct, rejection off: seed 1 train 27/4906, validation 7/1200; seed 2 train 325/4906, validation 65/1200. With the frozen tau: 0/1200 and 1/1200. The gate was 80% on both sets.
2. **The model selected by validation is the untrained start state.** Training lowers the loss about sevenfold while driving validation to 0/1200 from sweep 25 on, so the patience rule kept sweep 0 (seed 1) or a near-start state (seed 2). The frozen parameters of this run are not a trained model.
3. **Cause, part one: the registered gate margin is infeasible.** Hinge (a) asks every true name-end to sit 8c above theta and every other position 8c below (16c of separation). On A2 validation the best possible ternary gate has a mean gap of 6.51c (`ideal_ternary_gate_gap_over_c_x100 = 651`). The hinge is then minimised by writing nothing: at the end of training theta is 10c, 0 of 4676 name-ends are written, and hinge (a) is 5.5e9 against under 0.4e9 for the other four together. This is an error in my registration, found only after the run.
4. **Cause, part two, and the real finding: a ternary linear gate on one frame does not localise name-ends on this trunk at any margin.** Gate-only fit on A2 (hinge (a) alone, positives weighted by negatives/positives, margins c/2, c, 2c, 3c, two seeds; diagnosis, not a registered run): the gate writes 74 to 90% of true name-ends while writing 2.4 to 3.8 times as many positions as there are name-ends; its argmax finds the question's name-end on 36 to 58% of items; the written set is exactly right on at most 11 of 1350 items. A larger margin makes it worse. So the one amended run the coordinator allowed (gate margin and class balance only) was predicted to fail and was **not run** (coordinator ruling, 5 Dec 21:10Z).
5. **No held-out evidence exists for this unit.** Everything below is A2 validation: the unit's own generator, disjoint names and nouns, same clause frames as training. It is not a sealed-panel result and must not be quoted as one.
6. Extraction dropped 106 of 5625 A2 TRAIN items (94 real, 12 no-source), all for "name or value not unique in passage"; 0 of 1350 validation items.

## What did learn (A2 validation, last training state, true positions given; diagnostic only)
| component | seed 1 | seed 2 | at start |
|---|---|---|---|
| key selection, true name-ends and true question name-end, rejection off | 1175/1200 | 1163/1200 | 467, 618 |
| value pointer at true name-ends (all facts) | 3990/4158 | 4022/4158 | 98, 1490 |
| gate argmax = question name-end | 605/1200 | 635/1200 | 15, 446 |
| true name-ends written | 0/4676 | 0/4676 | 2165, 3012 |

Reading (mine, untested beyond these numbers): with positions given, the name-end state keys the right slot for unseen names 97 to 98% of the time and a ternary pointer finds the value 96 to 97% of the time. Without positions the read has nothing to select from. This repeats claude-490 (24/24 with name-end positions given; killed without them). **The blocker is finding the name-end, not keying on it.**

## Rival explanations not excluded
- The key and pointer numbers come from the unit's own frames (10 clause frames, 4 question frames). They may be frame memorisation; only H2 (12 other clause frames, 5 question frames, other names) could say, and it was not read.
- The gate may fail because steepest single-move descent with a noisy minibatch is a weak optimiser, not because the information is absent. The 6.51c mean gap against a ±2c to ±4c spread says the classes overlap along the best ternary direction, but a non-ternary integer gate or a two-frame gate was not tried.
- Key selection was measured with the true question position; the end-to-end read also needs that position, which the gate finds about half the time.

## What ran
- Lists: 351 candidate names, 319 candidate nouns vetted with the extractor on Wick; 180 distinct single-BPE nouns, 292 names kept (only 38 names are single-BPE; 58 final-token ids are shared by several names). Pools split by hash: A2 122 names / 89 nouns, H2 170 / 91, disjoint (`lists/POOLS-SHA256SUMS`).
- CONTRACT-H2 committed (2bbaad6aa) before the A2 generator existed. H2 block 1 built and sealed by fresh-context agents on Wick: 800 real (400 twin passages) + 200 no-source, 0 dropped by the dry run, label-only reachability 800/800 (`evidence/H2-SEAL.md`, hashes only).
- A2 TRAIN 5625 items, validation 1350 (`evidence/a2-SHA256SUMS`); frames extracted twice per set, byte-identical (`evidence/a2-*-manifest.json`).
- Training: registered recipe (five hinges, margins 8c/2c/2c/2c/2c, minibatch 512, patience 600, max 4000), seeds 1 and 2, Wick CPU, 187 s and 108 s (`evidence/seed*-train-result.json`, `seed*-train.log`).
- Diagnosis on A2 only: `slot2 diag` (`evidence/diag-seed*.json`), `slot2 gatefit` (`evidence/gatefit-*.json`).
- `slot2` unit tests 9/9 (generator rules, planted-structure training, controls, derangement, label strip, token-identity row). The scorer, rows R0 to R4 and all controls exist and are tested on planted data but were **never run on real frames**, since no model passed the pre-read gate.

## Deviations and disclosures
1. **The PR carries build code that merged with the ORDER's PR** (#4541) rather than a separate one; auto-merge was switched off until this REPORT and its review.
2. **A2 generator changed after its hashes were first committed** (no-source items now carry the passage's facts, needed as training targets). Hashes were re-registered (2de89e87c) before any training; a first extraction on the old set was stopped after 78 s and discarded.
3. **Extractor change**: `dot_id` added to the manifest (no drop-rule change); `NAME_GROUPS_FILE` and `ASKED_ONLY` modes as registered.
4. **Clarifications I made while building, not in the ORDER text**: R0 uses the true question name-end as its query position; hinge (e) trains the pointer on every fact's window, not only the asked one; tau during training is the midpoint of the 90th percentile of asked distances and the 10th percentile of no-source minima on the minibatch; one best move is applied per sweep; model selection is by A2 validation slot-correct every 25 sweeps; R3's tau uses the same TRAIN rule on untrained masks. None of these was exercised on a sealed panel.
5. **H2 build**: the first builder agent stopped at its context limit before the dry run; a second fresh agent finished from the first one's files. Reachability was checked by the validator's recomputation of the extractor's rule, not by a model run. A relaunch was needed after a typing slip in the first launch prompt, before any file was written. I have read no H2 item text.
6. **Diagnosis after a failed gate**: `diag` and `gatefit` were written and run after the registered run failed, on A2 only. `gatefit` is a 4-margin by 2-seed sweep, i.e. tuning on A2; it was used to decide not to run the amended recipe, not to pick one.
7. Recipe fields `gate_margin_c_num/den`, `gate_balance`, `gate_only` were added to `TrainCfg` after the run; the defaults equal the registered recipe.
8. `evidence/seed*/frozen.json` was not written: nothing was frozen, because the pre-read gate failed.
9. Banned-term grep over the unit folder: only this unit's ORDER rule text matches.
10. The pivot note says leads are assigned after Casey's pick; I acted on the coordinator's relay of that assignment and of the rulings quoted here, not on Casey's own words.

## Decision and successor
Coordinator ruling (5 Dec 21:10Z): close claude-501 as KILL with the component evidence, keep H2 sealed, skip the amended run, and take localisation as the next unit: **keys trained against every passage position, so that no write gate is needed**, same kill shape, red-teamed, using H2. Closing the slot-addressing mechanism for this trunk remains the owner's call (CHARTER 4.1); this unit closes only the ternary write gate.
