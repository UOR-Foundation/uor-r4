# claude-525 report — stage 2 of the read harness: NO VERDICT by the recorded rule, and the trained read is under the bar anyway [claude]

Headline: **M2 blind complete correct replies, 21/128 (claude-484), bar 52/128. Not moved.** No model was trained on a corpus, no sealed panel was read, $0 (4 CPU cores, 95 seconds, `evidence/run1.jsonl`, sha256 starts cf9be16ccbbfbd61).

What this unit was for (goal lock: a working, laptop-local, geometric chat model first): decide whether a read made of per-token rows, sign codes and bounded integer dots can answer a question worded differently from the stated fact, at 4,096 tokens. It has not decided it.

## Negatives first
1. **No verdict can be drawn under the recorded rule.** The hand-set reference reader (H-oracle) had to be at least 95% everywhere or the harness counts as unsound. On seed 20261206 it elected the right sentence on 98.2%, 89.2% and 68.9% of told questions at 64, 512 and 4,096 tokens (the other two seeds: 99.1 to 100%). Its rows are exact; what failed is the threshold, which is trained by the same one-step rule and landed badly on that seed. So the threshold rule is not stable, and it is shared by every reader here.
2. **The trained read (H-dot) is under the pass bar on its own numbers.** Whole answers right, pooled over three seeds: 94.4 to 96.3% per told category at 64 and 512 tokens, 93.5 to 94.2% at 4,096 (bar: 95% pooled in every category at every length). Per seed, told accuracy is 93.0 to 95.9%. Lowest single cell 91.6% (both wordings held out, 4,096, n = 201; Wilson lower bound 87.0%, bar 90%).
3. **The bit read (H-ham: XOR and popcount on sign bits of the same rows) fails clearly:** 69% told at 64 tokens, 66% at 512, 55% at 4,096; not told 94%, 86%, 57%. Even with hand-set rows it reaches only 78 to 87%. Reducing a sum of three to five word codes to one sign bit per position loses too much. The multiply-free form of this read does not work as built.
4. **A control failed as written, and the fault is in the order again.** H-shuf (pointer label moved to a random sentence) was to stay within 10 points of H-id. H-id answers 0% of told questions (name match alone never clears its threshold), while H-shuf answers 38 to 45% at 64 tokens, 19 to 22% at 512 and 7 to 8% at 4,096. H-shuf's threshold collapses and it elects a recent sentence; the question-blind reference (gold is simply the latest stored sentence) is 38 to 40%, 9 to 10% and 2%. So H-shuf sits at or up to 12 points above the blind reference, not above a question-using baseline. The right reference was the blind rate, not H-id. The swap control held: 0.0 to 0.2% for H-dot.
5. **The training rule in the order as first written did not work** (32 to 38% told after 2 to 8 passes on the development seed). The rule that produced the numbers above was found on development seed 7 before the recorded seeds ran (count pass, then margin passes; ORDER, amendments). That is tuning on a seed outside the recorded three, stated here.
6. One election reads every stored sentence: 427 to 435 reads per question at 4,096 tokens. Stage 1's bound was 64 per token. No constant-read address was tested.
7. Not run: the survey thread's designs (docs/program/READ-SURVEY.md), an off-path softmax reference, an interaction probe (a word whose meaning depends on its partner), the gradient-trained integer attention of Path A.

## Numbers (whole answer right, pooled over three seeds; lowest single-seed cell in brackets)
| reader, read | length | both wordings seen | question wording held out | statement wording held out | both held out | multi-token value | restated | not told |
|---|---|---|---|---|---|---|---|---|
| H-dot | 64 | 95.0 (94.4) | 94.7 (93.7) | 94.4 (93.7) | 95.8 (94.5) | 94.9 (94.3) | 95.1 (94.1) | 99.8 (99.5) |
| H-dot | 512 | 94.6 (93.9) | 95.4 (94.4) | 94.6 (93.3) | 96.3 (93.5) | 94.9 (94.3) | 95.2 (94.5) | 99.6 (99.3) |
| H-dot | 4,096 | 93.5 (92.6) | 94.2 (93.3) | 93.7 (93.4) | 93.7 (91.6) | 93.6 (93.2) | 93.9 (93.1) | 98.2 (98.0) |
| H-ham | 64 | 69.3 | 69.8 | 69.3 | 68.8 | 69.6 | 70.3 | 94.4 |
| H-ham | 4,096 | 55.1 | 56.2 | 56.4 | 54.4 | 55.0 | 56.7 | 56.5 |
| H-oracle, dot | 64 | 99.4 (98.4) | 99.2 | 99.5 | 99.2 | 99.4 | 99.5 | 97.1 (90.7) |
| H-oracle, dot | 4,096 | 89.2 (69.9) | 88.8 | 87.5 (65.4) | 89.6 | 88.9 | 89.0 | 80.4 (46.1) |
| H-id (nothing learned) | all | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 99.5 to 100 |
| H-shuf | 64 / 512 / 4,096 | 41.9 / 20.8 / 7.2 | | | | | | 18.9 / 16.4 / 9.0 |

Every category has at least 200 scored questions per length and seed (the driver adds test episodes until it does). Election and whole-answer accuracy differ by under half a point, so the errors are elections, not copying.

## Against the recorded rules
- H-oracle at least 95% everywhere: **not met** (seed 20261206). Rule: no verdict is drawn.
- PASS: not met in any reading (pooled under 95% in 13 of 21 cells; H-ham far under).
- KILL (held-out election under 80% at length 64): not triggered; held-out election is 93.7 to 95.8%.
- Controls: swap held; H-shuf failed as written (negative 4).

## What the numbers do show, without a verdict
- Wordings never seen together are answered as well as wordings seen together (93.7 to 96.3% against 93.5 to 95.0%). Whatever the remaining errors are, they are not about the novelty of the wording pair. This is single-word association carried to unseen pairs; the task is additive by construction, so it is not evidence of composition.
- Length costs little: told accuracy falls about 1.5 points from 64 to 4,096 tokens with about 430 stored sentences.
- With nothing learned, the read answers nothing (0%) and with shuffled labels it falls to the blind rate, so the association is learned from the pointer label.
- Silence when not told is 98 to 99.8% for the trained dot read.

## Decision
Under the order: this candidate may be changed once, in a new order. The change is not to the read but to the threshold rule (averaged or annealed, for every reader including the oracle), with the control reference corrected to the question-blind rate. The same order takes the survey's shortlist under the same bars (rotation-bound Hamming keys with counted codes, sign-key delta memory, re-ranking integer attention), an interaction probe, and the off-path softmax reference on the held-out cells. If the dot read still misses 95% after the threshold fix, or fails the interaction probe, this report's line closes and the statement to the owner is that a linear word association is not enough.

No corpus training is ordered. The working chat model is not started by this result.

## Lessons for the next order
- A reference reader that shares a trained part with the candidates (here the threshold) is not a reference for that part. Give it a fixed, derived threshold.
- A shuffled-label control is read against the question-blind rate. This is the second time a control reference was wrong in this line (claude-514).
- Fix the training rule on a development seed before recording bars, and say so in the order from the start.
