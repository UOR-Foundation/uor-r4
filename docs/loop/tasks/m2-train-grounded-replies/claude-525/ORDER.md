# claude-525 order — stage 2 of the read harness: questions that name the fact in other words [claude]

GOAL LOCK (Casey, 6 Dec 2026 12:59 PM ET, verbatim): "when I say a frontier geometric languagemodel that can run locally on a laptop - THAT IS THE END GOAL / we need a working model first / then we make it frontier".

What this unit closes toward the working model: a chat model must answer "where does Ana work?" from "Ana has a job at the bakery" said thousands of tokens earlier. Every real run failed there (claude-484 21/128 blind, bar 52/128; claude-514: the gap is transfer to unseen wordings). Stage 1 (claude-524) showed memory at computed addresses holds 4,096 tokens when keys repeat exactly and that no design answered an unseen key mapping. This unit tests, in minutes and at $0, whether a read with a learned word association, trained without softmax, answers wordings it was never shown together. Headline (M2 blind 21/128, bar 52/128) cannot move here.

## Task (one episode type, DIALOG; vocabulary 4,096)
Special ids: SEP, QO (question opens), QC (question closes), NT ("not told").
Word classes, fixed for the whole run and never given to a reader:
- 64 function words (appear everywhere).
- Slots: 8 topics x 8 relations = 64. Each topic has 4 statement words and 4 question words; each relation likewise. All 128 statement words and 128 question words are distinct ids. A single word never names a slot; the pair does.
- Content tokens: all remaining ids. Names, values and most filler are drawn from them, fresh per episode.

Sentences:
- Fact: a name, one topic statement word and one relation statement word in random order, zero to two function words interleaved, then a value of one to three content tokens, then SEP. The name is not last before the value.
- Question: QO, the name, one topic question word, one relation question word, zero to two function words, random order, QC. Then the answer: the value tokens and SEP, or NT and SEP.
- Filler: four to nine tokens, 60% content, 20% function, 20% statement or question words, then SEP.
Episode at length L (64, 512, 4,096): names 1, 2, 4. Events drawn until L: 40% fact (one in four restates an existing (name, slot) with a new value), 35% filler, 25% question (30% of questions ask a (name, slot) not yet stated; gold NT). The answer to a restated fact is the latest value.

Held out, never in any training episode: for slot s with topic synonym a and relation synonym b, question pairs with (a+b+s) mod 4 = 0 and statement pairs with (a+b+s) mod 4 = 1. Every word still appears in training in other pairs.

Scoring is the whole answer (every value token and the end), per question, in categories: told with both wordings seen; held-out question wording; held-out statement wording; both held out; multi-token values; restated; not told.

## Candidates
- **H-dot (hinge-trained word association, integer dot).** Every token has a fixed random sign code of 512 bits. A sentence key is the integer sum of its tokens' codes up to the value. A question vector is the sum over its tokens of (4 x the token's own code + the token's trained row). Trained rows start at zero. Election: one bounded integer dot per stored sentence; the latest sentence at or above a trained threshold wins; none above gives NT. Training is local and has no softmax: after each training answer, the stated sentence that ends with the gold answer is the pointer label; if it is not above every other sentence by a margin, each question token's row gets plus the gold key and minus the top wrong key; the threshold moves by a fixed step on a wrong told/not-told call. The value is copied from the elected sentence: its longest run of final tokens that a trained per-token counter calls "not frame".
- **H-ham (the same rows, read in bits).** Question vector and sentence keys are reduced to their 512 sign bits; election by XOR and popcount, own trained threshold. This is the form that runs on a laptop without multiplies.
- **H-id (baseline, nothing learned).** H-dot with all trained rows left at zero: only exactly repeated tokens (the name) match. This is the exact-repeat address of claude-512 in this harness, and it is the baseline the controls are read against.
- **H-shuf (control).** H-dot trained with the pointer label moved to a random other stated sentence.
- **Swap control (on H-dot, at test).** The question is replaced by another told question of the same episode about a different key; the rate at which the original gold sentence is still elected is reported next to H-id's rate (lesson of claude-514: a swapped-input control is read against a baseline without that input, not against 1/n).
- Not in this race, stated: gradient-trained integer sparsemax attention (Path A) is not ported; R3-type recurrent state failed stage 1 and is not rerun; designs from the survey thread (DeltaNet, HRR and others) enter as later candidates under the same bars when their specs arrive.

## Protocol
Seeds 20261128, 20261205, 20261206. One reader per seed, trained on 2,000 episodes of length 64, 200 of 512 and 20 of 4,096, two passes, then frozen and tested on fresh episodes: 400 of 64, 100 of 512, 16 of 4,096. A reader sees only the token stream; in training it also sees the answer tokens that follow each question, as a language model does. Reported per candidate, seed, length and category: correct / scored; reads per question (largest); for told questions also whether the right sentence was elected (so election and copy errors are separated).
If any category has under 200 scored questions at a length summed over the test draw, the driver adds test episodes until it has, before any reader is scored (lesson of claude-514).

## Bars (recorded before any run)
- **PASS:** H-dot or H-ham at least 95% in every category at every length on every seed.
- **Controls must hold or a pass does not count:** H-shuf told accuracy within 10 points of H-id; swap control within 5 points of H-id's election rate.
- **KILL of this design:** held-out question wording or held-out statement wording under 80% at length 64 on any seed. Then the report says plainly that a hinge-trained word association does not compose and no variant of it is ordered; the next candidates are the survey thread's.
- Between: FAIL, reported per category; one changed design at most, as a new candidate in a new order.
- No retuning after seeing test numbers. Constants fixed here: code 512 bits, own-code weight 4, margin 512, threshold step 64.

## What a pass would and would not mean
- It would mean: a read made of per-token rows, sign codes and bounded integer dots, trained by a local margin rule, binds a question to a fact through word pairs it never saw together, at 4,096 tokens, and stays silent when not told. That design becomes the read of the working chat model and the next unit trains that model.
- It would not mean real language works. Limits built into this task, stated now: (1) words come from a closed synthetic inventory with clean synonym sets; real words are learned from a corpus; (2) values are the tail of the fact sentence and value tokens never serve as frame words; claude-513 found real values are not that clean; (3) one election per question costs one read per stored sentence (about 500 at 4,096), above the 64-reads-per-token bar of stage 1 at its peak; the mean per token is reported and a constant-read address for the same codes is a later step; (4) sentence boundaries and question marks are given tokens.

## Rivals this unit cannot separate
- The task was built by the same author as the candidate. The held-out wording pairs and the two controls are the only protection; a fresh-context red team reads this order before the run.
- A linear word association suffices here because slots are additive (topic + relation). Language needs more than additive matches; a pass here does not show that.

## Scope and cost
One Rust program in this folder, no dependencies, CPU, minutes, $0. No corpus, no model file, no sealed panel.

## Amendments recorded before any run on the recorded seeds (6 Dec, about 19:00Z)
These replace the text above where they differ. Everything here was fixed using a fresh-context red team of this order and runs on **development seed 7 only**. No recorded seed (20261128, 20261205, 20261206) had been run when this section was committed.

Red team (9 findings, verdict "run after fixes") and what was done:
1. Stored spans. Only fact and filler sentences are stored and can be elected. Question spans and answer spans are never stored, scored as candidates or used as labels. The pointer label is the latest stored sentence that ends with the gold answer.
2. Restated facts and the election rule. Training matches the election rule (latest sentence at or above the threshold): the labelled sentence is pushed above threshold + margin; for a told question every *later* sentence, and for a not-told question every sentence, is pushed under threshold - margin (the 8 highest violators). Older sentences are never pushed down by a told question, so an older statement of the same fact is not a negative.
3. KILL is judged on held-out *election* accuracy, and only if election on seen wordings is at least 95% on the same seed. A fourth reader, **H-oracle**, has its rows set by hand (each question word carries the codes of its class's statement words) and only its threshold trained. If H-oracle is under 95% on told or not-told at any length on any seed, the harness is unsound and no verdict is drawn.
4. Controls are one-sided, per seed and length: H-shuf told accuracy at most H-id + 10 points; swap rate at most H-id's swap rate + 5 points. The share of told questions whose gold sentence is simply the latest stored sentence is reported as the question-blind reference. Controls are reported for the dot read and the bit read.
5. Scope of a pass. Slots are additive (topic + relation) and every word is seen in training with three of its four partners. A pass therefore shows **transfer of single-word association to unseen pairs**, not composition in general. No interaction probe (a word whose meaning depends on its partner) is run in this unit; adoption as the working model's read is conditional on one.
6. Bar. At least 200 scored questions per category, length and seed. A cell passes if its Wilson 95% lower bound is at least 90%; PASS needs every cell to pass and at least 95% pooled over seeds in every category at every length.
7. Constants, fixed on seed 7: code 4,096 signs per token; own-code weight 4, applied only to tokens the trained counter calls "not frame"; margin 4,096; rows are 32-bit with 8 fractional bits, no saturation; thresholds start at 0; bit-read threshold step 1, trained in the last pass; H-id and H-oracle train only the threshold, by the same rule; the same training episodes in the same order in every pass.
8. Generation, as implemented: filler content is drawn uniformly and may by chance repeat a name or value; a restatement redraws its wording; held-out pairs can occur by chance inside filler, never in a training fact or question; names are distinct, value tokens are drawn with replacement; the four wording categories partition told questions and are assigned by the gold (latest) fact; "multi" and "restated" overlap them.
9. Added limits: question and statement vocabularies are disjoint (real language shares them); training includes length 4,096, so the 4,096 result is in-distribution; one election reads every stored sentence (about 430 at 4,096) and no constant-read address is tested.

Change of the training rule, found on seed 7 and recorded here as a negative: the rule as first written (one margin step per mistake, fixed step) reached 32 to 38% told after 2 to 8 passes and 84% after 24. A smallest-sufficient-step margin rule alone plateaued at 84 to 92%. The rule now fixed is: **pass 1 counts** (each question token's row accumulates the labelled key, minus the tokens the question repeats, minus the mean key of the other stored sentences; rows are then divided by count + 64 and multiplied by 16); **passes 2 to 4** apply the smallest-sufficient-step margin rule; **passes 5 and 6** the same at one quarter step. Six passes in all. On seed 7 with these constants: told 95 to 96%, not told 97 to 99.6%, H-oracle 99%. The bit read (H-ham) was 52 to 64% told on seed 7 and is expected to fail; it is run and reported.

The candidate name H-dot now means this count-then-margin rule. The survey thread's shortlist (docs/program/READ-SURVEY.md, PR #4614: rotation-bound Hamming keys with random-indexing codes, re-ranking integer attention, sign-key delta memory) and its request for an off-path softmax reference on the unseen-wording cell are **not** in this run; they are the next order.
