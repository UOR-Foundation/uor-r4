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
