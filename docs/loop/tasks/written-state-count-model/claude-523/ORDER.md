# claude-523 order — does the zero-layer row model keep up with the count tables when the tokens triple? [claude]

Parent: claude-521 REPORT (PR #4606). Asked for by the chief architect's thread (relay 6 Dec 2026 17:04Z: "a token ladder of the zero-layer rows model ... Z22 at 735M tokens on three seeds, then one pass of the 2.09B reference TRAIN ... read against the count tables at equal tokens ... with the claude-520 split on the tapes. Rule to pre-register: the gap to the best count table at equal tokens shrinks, holds or widens ... also report the share of windows holding both rows at each budget, since crowding grows with tokens. This is the budget rival and replaces P4 as written"), under Casey's standing direction to run independent work in parallel and the coordinator's standing rule for follow-ups under $50. Not Casey's own words. Written before any run. Headline served: the project goal (language quality of the trained geometric line at laptop cost). It moves no milestone number and opens no sealed panel. Numbers are micro-BPB on DEV-tune (10,807,417 targets), bet 3's `q0` scorer, k by `scale` on TRAIN records first.

## Plain statement
claude-521's zero-layer model with 2^22 context rows per window length (Z22) is 93,987 ahead of the two-token count table and 76,250 behind the three-token count table, both counted on the same 250M tokens. A count table gets better with more tokens for free. Does the row model keep pace, with the table size held fixed? This unit trains the same model on 735M tokens and compares it with the count tables counted on those 735M tokens.

## Scope decision, stated before anything runs
The request has two rungs. This ORDER runs the first and does not run the second.
- **735M: run here.** It is the whole of the proto2 training file (the trainer reads the first 685M + 50M tokens of it and refuses more), the same data source as the 250M rung, bet 3's `f0` recipe, and its count tables already exist on Wick (S735: two-token 2,369,373, three-token 2,177,452).
- **2.09B: not run here, sent back with what it needs.** The 2.09B reference stream is a different corpus (plain text records, not the proto2 dialogues), the trainer cannot read it (it pins the proto2 file by hash and builds its stages from dialogues and an answer mask the reference stream does not have on Wick), and there is no three-token table at 2.09B (orders 0 to 2 and the order-10 reference only). A 2.09B rung would change the data source and the loss mask together with the budget; claude-506 measured the data-source effect alone at 0.365 bits per byte. It needs its own decision on the mask and its own trainer change, so it is reported to the chief architect as a separate unit and is not folded in here.

## Runs (zero layers, 2^22 rows per length, claude-521's trainer and size build, no source change)
- **Z22-735, three seeds** (20261128, 20261205, 20261206): `--pretrain-tokens 685000000 --pretrain-stages 5 --sft-tokens 50000000`, otherwise claude-521's Z22 command. This is `f0`'s token plan.
- **Z22-250, two more seeds** (20261205, 20261206): claude-521's Z22 command unchanged, so that the 250M rung has the same three seeds as the 735M rung. (Seed 20261128 exists: 2,298,257.)
No rerun. Seeds change batch order and initial values, not the token set.

## Checks before the runs (each a stop)
1. The trainer binary is claude-521's 2^22 build (sha256 in its `evidence/build.txt`), or a rebuild with equal kernel and cubin hashes, recorded.
2. Stage plan of Z22-735 printed by the trainer equals `f0`'s (tokens seen per stage; S735 = 734,971,210 tokens planned), and Z22-250's equals claude-521's.
3. No throwaway is needed: the same binary, model shape and table trained cleanly in claude-521; the first Z22-735 run's first 200 steps stand in (falling loss, no kernel error), and the pod is stopped if they fail.
4. Cost notice to the coordinator. Expected $3 to $6 (about 40 minutes per 735M run and 10 per 250M run on one RTX 5090 at claude-521's 473,000 tokens/s); stop line $20. A watcher destroys the pod.

## Measurements
- Per model: DEV-tune tape, `tally` against the count tables of its own rung (S250 or S735, one-, two- and three-token).
- Per rung: mean and range over the three seeds of the model's score and of its difference to the two-token and three-token tables (per-seed paired bands as well).
- `paired` Z22-735 against `f0` (six layers, no rows, 735M, seed 20261128: 2,375,664), reported.
- Crowding per rung: with classes computed for the 2^22 table on the rung's own slice (S250, S735), the share of DEV-tune targets whose two-, three- and four-token window holds both rows, holds neither, and is absent from the slice; and the split of each model's gap to the three-token table by row-share class.
- Costs: tokens/s, wall time, peak GPU memory, pod cost; host memory of the split at 735M (not measured before).

## Reading rule (fixed here)
Let G3(rung) be the three-seed mean of (Z22 minus the three-token table of that rung), and G2(rung) the same against the two-token table. Let s be the larger of the two rungs' seed ranges of G3 (max minus min over the three seeds). The margin is m = max(15,000, 2s).
- **shrinks**: G3(735M) ≤ G3(250M) − m. The row model gains on the best count table as tokens grow.
- **holds**: within m either way.
- **widens**: G3(735M) ≥ G3(250M) + m. The count table pulls away; with the table size fixed, more tokens mean more crowding, and the crowding measurement says whether that is where the loss sits.
- G2 is read the same way and reported beside; the branch is named by G3, the best count table that exists at both rungs.
- What each branch unlocks is the chief architect's to decide in TRUNK-PLAN (this unit replaces P4 as written). This lab's proposal, stated now: on **widens**, the next table arm must scale rows with tokens (or change the address) before any larger budget is bought; on **holds** or **shrinks**, the 2.09B rung is worth its trainer change.
- If the three seeds of a rung do not agree in sign on (Z22 minus three-token table) the rung is reported as unresolved and no branch is named.

## What this cannot show (said before the numbers)
- Two rungs make a slope, not a law.
- The 735M rung uses five pretrain stages and the 250M rung two (each is the recipe of its equal-token six-layer model). Stage count changes with the budget.
- These are next-token scores. claude-521 showed a zero-layer model gives one identical continuation to every prompt; nothing here bears on replies.
- Table size is fixed at 2^22. A "widens" result does not say the row idea fails with tokens, only that this table does.

## Stop and ask
A check fails; the pod passes $20; the trainer refuses the 735M plan; a result needs a measurement this ORDER does not name; anything touches a sealed panel.

## Amendment 1 (6 Dec 2026, before any run): red-team fixes and one addition from the chief architect

A fresh-context red team returned FIX with ten findings. The chief architect (relay 17:13Z) approved the scope and asked for one more reported number. Where this amendment and the text above differ, the amendment holds.

1. **The rule is read per seed, on the change, not on the sign of a rung.** The sign test above is struck: a large shrink is the case most likely to put the 735M seeds either side of zero, and the struck text would have named no branch for it. For each seed i, D_i = (Z22 − three-token table) at 735M minus the same at 250M. G-change = mean of the three D_i. s = the larger of the two rungs' seed ranges of Z22. m = max(15,000, 2s).
   - **shrinks**: G-change ≤ −m and every D_i < 0.
   - **widens**: G-change ≥ +m and every D_i > 0.
   - **holds**: |G-change| < m.
   - **unresolved**: anything else (the mean passes a line but a seed disagrees in direction).
2. **The margin leans toward "holds", and that is said here.** m grows with the observed seed range, so a noisy rung widens the holds band. The floor of 15,000 is about a third of what the three-token table itself gains from 250M to 735M (2,222,007 − 2,177,452 = 44,555) and about ten times the seed spread of the layered model at 250M (1,431). If 2s > 15,000 the result is reported as **noise-limited**, and "holds" then unlocks nothing without the chief architect's review.
3. **Fewer than three finished seeds on either rung: no branch is named** and the unit goes to Stop and ask. A run that dies (crash, refusal, non-finite value) is reported with its log; "No rerun" above means no rerun to improve a number, and a rerun of a dead run needs the reason written first.
4. **Two checks added before the runs (each a stop).** (a) The 250M run's tokens are a prefix of the 735M run's: the trainer reads the first (pretrain + SFT + 2M) tokens of the pinned file in order; the device confirms from the two plans and the S250 / S735 slice files that S250's bytes equal the first bytes of S735. (b) The S735 slice holds exactly the tokens the 735M plan trains on (734,971,210), and a re-tally of the stored S735 tapes on DEV-tune reproduces 2,369,373 and 2,177,452 with the same tool and settings as S250.
5. **Crowding is reported, not read.** The sentence "the crowding measurement says whether that is where the loss sits" is struck. All six tapes are split under one fixed class set (classes computed from the S735 slice at 2^22 rows) so both rungs are compared on the same targets; the REPORT gives, per class, the gap to the three-token table at each rung and the share of G-change that falls in "holds neither row" and "share under 10%". No threshold is attached; it is a description.
6. **What changes between rungs is the whole plan, and the branches are named that way.** The 735M rung uses f0's plan (685M pretrain in 5 stages, 50M SFT) against the 250M plan (200M in 2 stages, 50M SFT): tokens per stage, stage count and the SFT share all change with the budget, and the 250M run's SFT tokens are pretrain tokens in the 735M run. The branches say "under f0's plan against the 250M plan". The clause "more tokens mean more crowding" is struck from the widens branch.
7. **k is fixed at 0** (what `scale` chose for every model in claude-521). If `scale` picks another k for a model, that score is reported beside the k = 0 score and is not used in the rule.
8. **Checks made concrete.** Check 2 compares the printed stage plan with f0's stage plan line by line (file: claude-506 evidence for f0; the device quotes it into evidence/plan.txt). Check 3's reference is claude-521's Z22 throwaway (loss 1,208,908 to 267,823 over 227 steps, 22,224 MiB peak). A refusal or non-finite value at any stage transition stops the pod and the unit.
9. **The 2.09B reasons, with pointers.** The data-source effect (0.365) is in claude-506/REPORT.md (U1). The corpus pin is in the trainer's source (claude-521/trainer, corpus sha check). In this ORDER's terms the reference corpus has one- and two-token tables and the ten-token reference, no three-token table; counting one is cheap and is added to what that rung needs, beside the trainer change. Chief architect 17:13Z: leave it out; decided after this unit reads (shrinks or holds: a one-text unit with 250M, 735M and 2.09B points on the reference corpus, no mask; widens: not worth the trainer change).
10. **Boundaries.** "Within m" means |G-change| < m; at exactly ±m the shrinks / widens line applies.
11. **Added at the chief architect's request:** the share of DEV-tune targets whose three-token window is absent from training at each rung (S250 and S735), reported beside the crowding shares, since that share is the part no table size can reach.

## Amendment 2 (6 Dec 2026, before any run): two checks failed as written and are restated

Nothing has trained yet. Two checks did not hold in the form Amendment 1 and the checks section gave them. Both are restated here rather than waved through, with what replaces them.

1. **Check 4(a), "S250's bytes equal the first bytes of S735", fails as written.** The two slice files agree for the first 99,996,953 tokens and then differ. The slices list whole records stage by stage; at each stage boundary of the 250M plan (near 100.0M, 200.0M and the end) the 250M plan skips a short stretch of about 5,000 to 6,500 tokens that the 735M plan, whose stages end elsewhere, reads. So the 250M run trains on a **record subset** of the 735M run's tokens from the same region of the same file, not a byte prefix. What the check was for (that the smaller rung's tokens are inside the larger rung's) is restated as: every record of the S250 slice is a record of the S735 slice. The device proves that record by record from the two slice.json files before the runs and writes the counts (S250 records, records found in S735, records missing) to evidence/slices.txt. Any missing record is a stop. The skipped stretches are reported as a count of tokens.
2. **The binary-hash check fails as written.** The pod rebuild's executable hash differs from claude-521's because the build path is embedded in it; the kernel source hash and the compiled kernel hash equal claude-521's. Replacement: those two hashes are recorded, and `finite --only ctxrows` (CUDA against the CPU reference, zero differences required) plus the negative gate run on this pod's build before the throwaway. A difference is a stop.

## Amendment 3 (6 Dec 2026, before any run): the subset check stopped on one record; decision to go on, with the reason

The record-by-record proof found 176,668 of S250's 176,669 records in S735 (byte-verified) and one missing: a 6,088-token record that straddles the 735M plan's first stage cut at token 137,000,000. The 735M plan drops it at that cut; the 250M plan, whose cuts are at 100M and 200M, reads it. So the 250M rung's tokens are a subset of the 735M rung's except for 6,088 tokens (0.0024% of S250), and the order of records differs between the two (lane packing). Amendment 2 made any missing record a stop. The stop was taken and this is the decision, written before any run:

- The runs go ahead. What the check protects is the reading "the 735M rung is the 250M rung plus more tokens". One record in 176,669 cannot move a three-seed mean by anything near the margin (15,000 micro-BPB at the least), and each rung's count table is recounted on that rung's own slice, so the table and the model of a rung always see the same tokens.
- The REPORT states the rung relation as it is: a subset apart from one 6,088-token record, different record order, different stage cuts. It does not say "prefix" or "superset".
- This does not change the rule, the margin or any threshold.
