# R4 trunk implementation plan (chief architect, 6 Dec 2026)

> **GOAL LOCK (Casey, 6 Dec 2026, 12:59 PM ET, verbatim):** "when I say a frontier geometric languagemodel that can run locally on a laptop - THAT IS THE END GOAL. we need a working model first. then we make it frontier."
>
> The owner sets the goal and no unit alters it. Order of work: a working geometric language model that chats coherently on a laptop, then frontier quality. Every ORDER states what it closes toward that working model. Rule since 6 Dec 17:55Z: no corpus or model training starts until a long-range read passes the synthetic mechanism harness (claude-524); the design that passes is the read of the working chat model, and training that model is the next unit.

Executes [TRUNK-SPEC.md](TRUNK-SPEC.md). Ordered; a unit starts when its inputs exist, not on a date. Every unit keeps the loop: ORDER, fresh-context red team before any run, REPORT negatives first, own review, merge queue. Headlines are those of `docs/harness/milestones.json`: **M2** blind complete correct replies, 21/128 today, bar 52/128; **M4 secondary** held-out quality, target at most 0.90 BPB at 512 windows, not measured on an accepted model (nearest number: `f0` 2.376 on DEV-tune, a different panel); **lead metric** tokens per second (CHARTER 1). Pod spend follows D95: caps 4 pods and $8/h, notice before hundreds.

## Units

| # | Unit | Owner | Headline it moves, today, target | Gate inside the unit | Kill | Cost |
|---|---|---|---|---|---|---|
| P0 | **Corpus context rows** (claude-508, PR #4565) | trunk-rows thread | M4 quality: `c0` 2,584,079 at 250M; target below 2,392,245 on three seeds, share c of the third token reported | checks 1 to 5 of its ORDER | (1) fails on any seed: closed at this size and budget | $15 to $40 |
| P1 | **Session-row census** (claude-509): with no model, count on token streams how often the asked name's earlier mention is among at most 8 computed anchors, how often each gold reply value token is in the candidate set (look-back continuation, then anchor window), how often no-source items give no candidate, and on DEV-tune how often a fired look-back equals the next token, by matched length | chief architect | M2: 21/128, bar 52. Decides whether P2 is built (spec C5, C6, C7) | instrument checks on planted streams | anything short of CLEARS (lower bounds: anchor recall 95%, value coverage 90%, silence 95%, the spec's C5 to C7) means P2 is not built as specified; under 90% recall or 70% coverage the mechanism is closed and the pivot is written; between, the REPORT says which split loses it and P2 is not started without a new ORDER | $0, CPU |
| P2 | **Session rows in the model** (new bet; starts only on the owner's pick, see the spec's note on three closed lines): copy vote in the head through one gate, gate trained by the local label, anchor register; one training run from the `sk16` recipe with the told-fact slice, two seeds | chief architect | M2: 21/128, bar 52 | pre-read gate on open generators: token-correct at least 15/21-equivalent (71%) where the set holds gold, answer-sentence starts no lower than control (C8, C9); then, model frozen and committed, sealed strict panel c at least 17/24 and H2 block 1 lower bound 80%; then one blind read of `blind128-20261205` by the measurement owner, where movement means the 95% interval's lower end above 21/128 and the bar is 52/128 | pre-read gate fails: closed, no second variant. Sealed gate fails: closed, panels recorded spent | about $10 to $30 (two runs of about 5 h on a 4090) |
| P3 | **Fold in Q1** (claude-505) and P0 | chief architect | C10 | none (reading) | Q1 DOES NOT SCALE: capacity plan is computed-address rows only; product-key memory stays at sk16 | $0 |
| P4 | **Row ladder**: the P0 arm at 735M tokens and at two table sizes, then one pass of the 2.09B reference TRAIN | trunk-rows thread, after P0 passes | M4 quality: `f0` 2,375,664 at 735M; target at most the three-token table 2,177,452 at 735M, then below R* 1,432,318 x 1.15 at 2.09B as the first rung toward C13 | P0 PASS or "(1) only" | three seeds per size; the two sizes' ranges overlap: rows do not scale, stop and write the pivot | notice first; 735M rung about $30 to $60, full pass about $40 to $80 per seed |
| P5 | **Training speed for the rows shape**: batch-256 held-out validation (E13), per-kernel profile of the rows arm, row-table update cost | efficiency thread | tokens per second: 14 to 15k at d1024 l6 on a 4090 (E10; thread report, not yet in the repo); target at least 30k with quality ratio inside seed noise on held-out | bit-identical or a measured quality band | quality ratio above 1.02 on held-out at equal tokens, or under 30k after E13 and one profile-led change: batch stays 170 and the rate is recorded as the miss | about $10 |
| P6 | **Browser and laptop serve of a rows model**: decode tok/s through `uor-chat` on M1 and the Studio worker, bytes read per token, digest parity | efficiency thread, after P0 has a model | lead metric and M7: native 1,498 tok/s on Wick one core (#4521) and Studio 613.9 steps/s (claude-472), both plain V4; target native no lower than 1,000 tok/s and Studio no lower than 400 steps/s | parity 128/128 | either target missed: row width or probe count is cut before P4's full pass | $0 |
| P7 | **State rows** (sign-code address beside the exact rows), three seeds | trunk-rows thread, after P0 | C13: beat exact rows alone by more than the seed spread | claude-508 side arm S has a number | gain not more than the seed spread: the generalising address is still missing; that is the next architecture question, taken to the owner as a choice | about $15 to $40 |
| P8 | **1B-equivalent run sheet**: row count, width, byte format, tokens, hours, dollars, from P4, P5, P6 | chief architect | project goal | P4 full pass and P6 measured | not written until both exist | notice to Casey before spend |

## Order and parallelism
P0 is running. P1 starts now on CPU and needs nothing from P0. P2's crate work starts when P1 clears its bar and the owner has picked it, in parallel with P0's pod runs; its training run rents its own pod. P3 is a reading due when Q1 lands. P5 runs now beside everything. P4, P6, P7 wait only for P0's model. Nothing here waits on a review day.

## What each outcome does to the plan
- P0 PASS and Q1 SCALES: both table families scale; P4 uses rows, product-key memory grows with them.
- P0 PASS, Q1 flat: rows only.
- P0 fails: the value path is suspected past one token of context (spec E1 only covers one); next is a zero-layer model **with** rows (one $2 run) to see whether rows help without layers, before any other trunk change.
- P1 clears, the owner picks P2, and P2 passes its sealed gate: first M2 movement since 3 Dec; blind read the same day.
- P1 fails: M2 cannot be reached by exact repeats; the remaining route is the ranking over state rows (P7 first), and the M2 rescope question goes to the owner as a choice.

## Standing rules for these units
One arm, one size, one decision table per unit. No sealed panel is read before the model is frozen and committed (`docs/program/panels.md`). Controls are count tables on the same tokens. Every number is reported with its unfavourable twin.

## P1 result (6 Dec, claude-509 and claude-510)
claude-509 as specified did not reach its decision sets: anchor recall on A3 TRAIN was 94.04% at best against a 98% fit rule. claude-510, the one registered follow-up (anchors only from repeats inside the question sentence), read the decision sets once: anchor recall 1,200/1,200 and 1,199/1,200, value coverage the same, lower bounds 99.5% or better on both sets; silence on no-source items 141/150, lower bound 88.99% against a 95% bar. **NOT CLEARED.** The census line is closed. C5 and C6 are met on generator text; C7 is not met by the address alone. P2 does not start on the plan's authority; it is with the owner as a choice.

## P2 result (6 Dec, claude-511 and claude-512)
- claude-511: code built (filtered copy read, vote once, gate label, model-file section, trainer arm; PR #4579), **STOPPED before training**: the base data has no no-source dialogs and the gate cannot see the match.
- claude-512 (redesign, red-teamed): **STOPPED at its first gate, G0d, at $0.** On the base TRAIN dialogs (`v2-noack`) the exact-repeat candidate set holds the first value token on 1,758 of 5,175 bare-value told replies (34%) and the whole value on 885 (17%); the bar was 85%. First-person questions share no rare token with the fact; and where a name does repeat (`third`, 100% anchored) the eight-token window holds the whole value only 45% of the time.
- Reading for C3: exact repeats are a correct computed address for "the same name again" (A3, `third`) and not for "the same attribute in other words". The P1 census passed on A3 because A3 is the first case. **P2 as an M2 lever is closed.** The filtered-read code is rule-agnostic and is kept for any later computed candidate rule.
- claude-513 (value-side census, $0): **FAIL.** Candidates taken as the rare-token spans of the user's messages reach the gold start on at most 85.7% of replies, and only with a set that overflows 32 positions on 46% of them; at a size that fits, half the values are missing. Invented values tokenize into pieces no rarer than the words around them.
- **Both computed addresses for told facts are closed.** C3 stands for corpus rows (the address is the context) and does not extend to told facts in a session, where the link from question to fact is the meaning of the attribute and needs a trained key. The M2 told-fact lever is the trained in-context read of Path A (claude-485 Stage 2). This plan's remaining units (P0, P3 to P8) are trunk quality, speed and serving and are unaffected.

## Trained read ceiling probe (6 Dec, claude-514)
**KILL by its recorded rule, $0.** A sentence-pooled read (question mean against one key per stated sentence, butterfly-class map fit offline on frozen f0 frames) elects the gold sentence on 93.7% of new-dialog and 90.6% of new-wording elections, but with the question swapped for another it still picks the original gold on 72.2% (chance 41%, allowance 5 points), so the control fails. Two defects of the ORDER are recorded in its REPORT: the control had no key-only baseline, and the gate did not include the existing trained read, which already wins the same elections at 91 to 92% on the claude-468 model. The blind gap of that family is a transfer gap, not an election failure on seen wordings. claude-515 is not ordered; no further read on frozen frames; the M2 read line is paused and waits on trunk quality (P0, P4, the claude-508 arms). The transfer question is first in line once a context-row trunk is frozen.

## P0 result (6 Dec, claude-508, PR #4565)
**CLOSED at this size and budget by its own rule (1).** Context rows (exact last 2, 3 and 4 tokens as the address, 262,144 rows per block) at 250M tokens read 2,414,484 / 2,413,053 / 2,413,654 micro-BPB on DEV-tune on three seeds, against the two-token count table's 2,392,245: +0.021 BPB behind, band above zero on every seed, 0.19 behind the three-token table. Share of the third token's value c = -0.13.
- What it did buy: 0.143 to 0.145 over `sk16` at equal tokens, the largest single gain of the V4 line at this budget, at a parameter count under `sk64`.
- What it did not show: any use of more than two tokens of context. On targets whose two-token context is absent from the training slice the arm is 0.237 behind the table.
- Side arm S (rows addressed by 18 layer-0 carry signs, one seed): 0.115 worse than X. State addresses carry about a fifth of what token addresses carry at this budget.
- Crowding: 35% of three-token and 57% of four-token DEV-tune windows share both rows with a more frequent training window (5.6% for two-token). **Erratum (claude-520):** the tool counted the two probes of a length as separate tables although they share one block; the corrected fractions are 8.9% / 41.1% / 61.9% for two-, three- and four-token windows.
- No model answers an everyday prompt (eight prompts, both arms and the control).

Consequences for this plan:
- **P4 (735M rung) is not earned and does not run.** P8 (1B run sheet) is not written. P6 may still measure serve speed on a rows model, since speed does not depend on the quality gate.
- **P7 (state rows) loses its premise as written**: its one number (side arm S) is below exact rows, not above. It does not start without a new argument.
- Q1 (claude-505) is interim: about -0.003 BPB per table doubling against a DOES NOT SCALE line of -0.063. If the final agrees, neither table family is the limiter at 250M tokens and the stock recipe.
- Three rivals for the P0 miss are open and the unit could not separate them: table size, row capacity (30 numbers through the same head against a whole next-token distribution per context), and budget (still falling at the end).

Next, in this order, each one decision:
1. **Collided against uncollided split of the P0 tapes ($0, trunk-rows thread, already requested).** If the arm matches or beats the three-token table on uncollided windows, the miss is table size and a larger table is the next rung; if it is still at the two-token level there, size is not the cause.
2. **Zero-layer model with rows (one run of about $2), the step this plan recorded for "P0 fails".** Rows help as much without layers: the layers add nothing past the rows and the trunk question is the value path, not depth. Rows help much less without layers: the layers are doing the work and the limit is elsewhere.
3. Only after 1 and 2: one unit on row capacity or on budget, whichever they leave standing. No second address inside P0.

The M2 read line stays paused. Its condition was a better trunk; this result means that condition is not met by context rows at 250M tokens, and the transfer question waits with it.

## Split of the P0 tapes by row ownership (6 Dec, claude-520, PR #4604; corrected tool, two reviews)
$0, no new model. Positive numbers mean X is worse.
- Three-token windows that hold both of their rows (5,067,269 targets, 47%): X against the three-token table +0.007 / +0.000 / +0.004 on the three seeds, a tie; against the two-token table -0.143 / -0.150 / -0.146. The no-rows `sk16` is +0.177 there.
- Windows that own 90% or more of the counts on both rows (2,247,082 targets): X is **0.114 to 0.119 better than the three-token table** on every seed; `sk16` is +0.013 to +0.015. The unit's pre-registered branch A.
- Where the P0 gap sits: of the +0.191 to the three-token table, +0.137 is in windows owning under 10% of their rows (3.50M targets), +0.034 in windows absent from training, +0.034 at 10 to 50%, +0.005 at 50 to 90%, -0.019 at 90% and over.
- Gap to the three-token table by sightings of the three-token window: 1 to 15 times +0.068 (35%), 16 to 63 +0.045 (24%), 64 and over +0.043 to +0.046 (22%), absent +0.034 (18%). Inside "64 and over" nearly all of it is in windows that lost a row to a more frequent one (+0.19 and +0.30 in bin), while windows of the same bin that hold both rows tie the table. The no-rows control shows a like pattern, so the split neither clears collisions nor convicts them (second review, REPORT at 0fe10c3ca).
- Not separable here: every window seen under 16 times holds neither row, so table size and "too few updates" are confounded.

Reading: **row capacity is not the limit.** A row of 30 numbers read through the head matches or beats a stored three-token distribution wherever the window owns its row. The P0 miss is in rarely seen, crowded windows. Two rivals remain, table size and budget, and the zero-layer unit at two table sizes (next, about $5, decision table recorded in its ORDER) separates the layers question and the size question. Step 3 of "Next" above is therefore not a row-capacity unit.

## P3: Q1 folded in (6 Dec, claude-505, PR #4560)
**DOES NOT SCALE**, on the nine final models (numbers from the unit lead's result note; the REPORT and its under-training check on the stage-1 snapshots were still to come, and that check can only turn the branch into "under-trained", not into SCALES). DEV-tune micro-BPB on seeds 20261128 / 05 / 06: `sk16` 2,557,539 / 2,557,737 / 2,556,856; `sk32` 2,552,375 / 2,555,582 / 2,553,350; `sk64` 2,545,565 / 2,547,791 / 2,547,225. Slope -0.0027 BPB per doubling of the product-key table over 3.9 doublings (interval -0.0034 to -0.0020), against a line of -0.063: fifteen times the table buys 0.4%. Caveats: 250M tokens, stock learning rate, top-K 4.

Decision by this plan's rule for "Q1 DOES NOT SCALE": **the product-key memory stays at `sk16`; capacity goes only into computed-address rows.** Spec C10 is read accordingly: its scaling test now applies to rows alone, and the first rows-size measurement is claude-521 (zero-layer, 2^18 against 2^22 rows per length).

## Where the trunk stands after P0, the split and Q1 (chief architect's reading, 6 Dec 12:25Z)
- Established at 250M tokens: exact-token rows are worth 0.143 over the plain trunk; a row matches or beats a stored three-token distribution wherever its window owns the row; the product-key table is not the limiter; state-sign addresses are worth about a fifth of token addresses.
- Not met: C13. The model is behind the two-token table overall and nothing shows use of context past what the rows' own addresses supply.
- Open, in order: table size against budget (claude-521); whether the layers add anything past the rows (claude-521); then, and only if a size gain is shown, one six-layer run at the larger table.
- Parked: P4, P7, P8, and the M2 read line.

## Zero-layer model at two table sizes (6 Dec, claude-521, PR #4606; numbers from the unit's evidence note, REPORT to follow)
One seed (20261128), 250M tokens, DEV-tune micro-BPB, all targets.

| model | score | against two-token table (2,392,245) | against three-token table (2,222,007) |
|---|---|---|---|
| Z0, no layers, no rows | 3,028,415 | +0.636 | +0.806 |
| `sk16`, six layers, no rows | 2,557,539 | +0.165 | +0.336 |
| X, six layers, 2^18 rows per length | 2,414,484 | +0.022 | +0.192 |
| Z18, no layers, 2^18 rows | 2,413,474 | +0.021 | +0.191 |
| **Z22, no layers, 2^22 rows** | **2,298,257** | **-0.094** (band -0.098 to -0.090) | +0.076 (band +0.072 to +0.081) |

- **Layers: L-none.** Z18 minus X is -1,010 micro-BPB (paired band -3,632 to +1,714). At 2^18 rows the six layers add nothing net over the rows alone. The zero hides structure: on three-token windows owning 90% or more of their rows the layered model is 0.065 better; on windows holding no row and on absent windows the zero-layer model is 0.010 and 0.021 better.
- **Size: S-yes on all three recorded conditions.** Sixteen times the rows buys 0.115 overall, 0.182 on low-share windows, 0.148 on windows seen 1 to 15 times. Every share class gains. This is the first model of the line below the two-token count table at equal tokens. It is one seed.
- Still behind the three-token table by 0.076, and the table is still crowded at 2^22 (7.61M of 10.81M three-token targets hold both rows).
- Costs: 386M parameters, 772 MB file, 22.2 GB peak GPU memory in training, 473k tok/s training, 36.1k tok/s decode on one Wick core, 1.4 s cold open, 360 bytes of rows read per token at either size.

What this changes:
- **Table size was a cause of the P0 miss**; row capacity was not (claude-520). Budget is still untested.
- **The zero-layer rows model is the cheapest known point of the line by a wide margin**: it trains at 473k tok/s against 14k to 39k tok/s for the layered trunk (4090 and 5090 figures of claude-505), roughly twelve times or more, and decodes at 36k tok/s on one core against the native M1 figure of 1,498 tok/s, at the same quality as the layered model at 2^18. Under the standing priority on operation efficiency that makes it the base for the ladder until the layers show a gain.
- C13 is still not met: a hashed table of rows read through a head is a count-like device. The claim it supports is "fixed bytes per token, no softmax, no matmul, count-table quality", not "beats counting".

Next (two units, in parallel, each with its own ORDER):
1. **The one six-layer run at 2^22 that S-yes earned** (same seed, compared with Z22 and X). claude-522, thresholds recorded in its ORDER before the run: the layered model better than Z22 by 20,000 micro-BPB or more with the band below zero, and the layers earn their place; within 5,000, the spec treats layers as optional and the ladder continues on rows alone; in between, a decision review.
2. **Token ladder of the zero-layer rows model** (735M and the 2.09B reference TRAIN, 2^22 rows, three seeds at 735M), against the count tables at equal tokens (three-token 2,177,452 at 735M; the order-10 reference 1,432,318 at 2.09B). At 473k tok/s the 2.09B pass is about 75 minutes of one card. This is the budget rival and the first look at whether rows keep pace with counting as tokens grow. It replaces P4 as written.

## Synthetic read harness, first race (6 Dec, claude-524)
Copy, induction, multi-query recall and alias recall at context lengths 64, 512 and 4,096, integer only, three seeds, 32 seconds on a CPU. Session rows with a hierarchical computed address: 100% on every cell. Sign-keyed superposition memory: passes at 2^16 cells (lowest cell 95.6%), fails at 2^12. **A fixed recurrent state read through trained state rows, the form the trunk has had: 0% at every length.** The pass of exact-key memory was expected and is not news; stage 2 (multi-token keys, unseen wordings, multi-token answers, "not told") is the next unit and decides the read of the working chat model. The corpus units still running (claude-522, claude-523) finish; nothing else on the corpus is ordered. P4, P7 and P8 stay parked.


## Synthetic read harness, stage 2 (6 Dec, claude-525): no verdict, trained read under the bar
Task: facts and questions use different words for the same slot (8 topics x 8 relations, four synonyms each side), wording pairs held out of training, multi-token values, restated facts, "not told", at 64, 512 and 4,096 tokens. Read: per-token trained rows over 4,096-sign codes, one bounded integer dot per stored sentence, trained by a count pass and a margin rule (no softmax). Result on three seeds: told 93.0 to 95.9% (bar 95% pooled in every cell; 13 of 21 cells under), not told 98 to 99.8%, held-out wordings as good as seen ones. The XOR and popcount form of the same read: 55 to 69% (fails). The hand-set reference reader fell to 68.9% on one seed because of the shared threshold rule, so by the recorded rule no verdict is drawn. The shuffled-label control was read against the wrong reference. Report: `docs/loop/tasks/m2-train-grounded-replies/claude-525/REPORT.md`.
Next (one order, no corpus training): threshold rule fixed for every reader, control reference corrected, the survey's shortlist (`docs/program/READ-SURVEY.md`) under the same bars, an interaction probe, and an off-path softmax reference. If the dot read still misses, the line closes with the statement that a linear word association is not enough.

## Synthetic read harness, stage 2 second run (6 Dec, claude-526): additive task passed, non-additive probe failed
Failures first. The trained read with pair rows reaches only 82 to 89% (pooled; lowest seed 66%) where a question word's meaning depends on its partner and a competing fact is stored; the bar is 95%. The XOR and popcount read of summed codes fails (told 85 / 67 / 39% at 64 / 512 / 4,096). Counted codes fail by construction of the task. One answer costs about 430 dots at 4,096 tokens.
Passed: the per-token-row integer-dot read (count pass plus local margin passes, no softmax, calibrated threshold) is at 98.4 to 100% pooled in every category at every length on the additive task, word pairs never seen together included, not told 98.7 to 99.9%; hand-set reader 99.5 to 100%; both controls hold.
Verdict by the recorded rule: single-word association only. Rung 1 is not passed in full. The read form is kept as a candidate and is not adopted. No further variant on this task. Next order (claude-527) is the feature side on real unsealed wordings: READ-MATH test T1 and a margin-trained sign code judged by T1. REPORT: docs/loop/tasks/m2-train-grounded-replies/claude-526/REPORT.md.

## Feature side, first census (6 Dec, claude-527): KILL of counted codes
Word codes counted from the 250M-token training stream (73.7M words), tested on 36 recorded attributes of the M2 v4 wording tables: a reworded question finds its fact among 8 at 50.8 to 53.6% for noun synonyms and 31.1 to 33.0% for verb paraphrases (chance 12.5%), among 36 at 30 to 35% and 17.5 to 18.8%. Bar to admit a code was 95% among 36. T1 gives 0.78 against 4.3 needed. Shuffled-stream and question-blind controls sit at chance, so the signal is real and about a third of what a read needs. Spelling codes fail. Counted codes are closed. What remains by READ-MATH Prop 2.2 is a code trained by a margin on paired text; that is corpus training of a small component and is with the owner as a decision. REPORT: docs/loop/tasks/m2-train-grounded-replies/claude-527/REPORT.md.

## Feature side, second census (6 Dec, claude-528): KILL of margin-trained word codes

One vector per word trained by a cosine margin on 4.07M pointer pairs of the stream (no softmax), judged by the claude-527 census on 36 held-out attributes: 47.8% noun synonyms and 37.9% verb paraphrases among 8, 30.6% and 19.3% among 36 (bar 95% among 36). Counting on the same stream: 50.8 / 31.1% and 30.3 / 17.4%. GloVe from 6B words, as a reference: 79.7 / 49.2% and 65.5 / 27.5%. Shuffled-stream training at chance; no test pair in the stream. Word-level codes are closed as the feature source; verb paraphrases need keys computed over the sentence.

Coordinator ruling 6 Dec 20:19Z: rung 1 is not passed by its written bar (the section above stands); rung 2 is opened on claude-526's additive result with the gaps recorded in OPERATING-MODEL section 3; paraphrase recall on real wordings is rung 4. **Next unit (rung 2): the integer-dot read inside the model as its long-range mixer**, keys and queries from the trunk state, margin signal, a store that grows with context; trained on text, measured against the three-token count table and the zero-layer rows model at equal tokens, with induction and copy probes on text. ORDER, red team, then pods under the caps.

## Rung 2 pre-test (6 Dec, claude-529): a copy read is worth half a bit per byte to the rows model
A census on tapes, $0, not a model ([REPORT](../loop/tasks/written-state-count-model/claude-529/REPORT.md)). Limits first: the three-token table given the same copy votes reads 1,733,805 and still beats the rows model with them by 29,795; the vote is mixed in outside the model with weights fitted on DEV-tune halves; the trained dot read alone is worse than exact matching (1,870,333 against 1,813,685); the cost is up to 4,096 dots per token; no reply was generated. Numbers: rows model 2,298,257 alone, 1,763,600 with exact-match and trained-dot copy votes from up to 4,096 tokens back (three-token table 2,222,007; paired band -471,613 to -445,164). At 64 tokens back the gain is 165,350, at 4,096 it is 534,657. Inside the combined read, training adds 38,200 over the untrained read and the combination is 50,085 better than exact matching alone. Foreign-context control 1.9% of the gain.

**Next unit (the ORDER's BUILD bar is met):** the read inside the model. By the ORDER the read goes into the trainer. The coordinator (21:01Z) put a stage before that, which the ORDER alone did not earn: the read in the integer CPU decoder, scored in-model, with weights fitted outside DEV-tune (held-out stream records), and the eight everyday prompts decoded and shown. No training starts until that stage reproduces the census. No further pre-test.
