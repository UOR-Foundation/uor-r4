# claude-528 report — KILL: word codes trained by a margin on pointer pairs do not carry M2's paraphrases [claude]

Headline: **M2 blind complete correct replies, 21/128 (claude-484), bar 52/128. Not moved.** No sealed panel was read. $0 (Wick CPU; four trainings of 18 to 86 s, one control training of 9 s, censuses of 31 to 69 s).

Verdict by the rule recorded before the run: **KILL.** On reworded questions among 8 stored facts the trained code M is under 50% on both cells (C2 47.8%, C3 37.9%; the rule reads the pooled rate, and the attribute interval of C2, 37.9 to 58.1%, crosses 50; C3's does not; chance 12.5%; bar to admit 95% among 36, where M reads 30.6% and 19.3%).

## Negatives first
1. **Recorded result (36 attributes never used in development, 3 seeds, 6,000 elections per cell, core-word score).** In brackets: 95% interval from 2,000 resamples of the attributes.

| code | k = 8: C2 | k = 8: C3 | k = 36: C2 | k = 36: C3 | T1: J over overdispersion (need 4.3) |
|---|---|---|---|---|---|
| K0 random per word | 11.5% | 10.0% | 3.8% | 2.3% | 0.14 |
| K2 counted on this stream (claude-527) | 50.8% [42.9, 58.8] | 31.1% [24.7, 37.3] | 30.3% [22.2, 39.6] | 17.4% [11.4, 23.7] | 0.78 |
| K2w counted, positive excess | 53.6% [45.4, 62.0] | 33.0% [26.5, 40.5] | 34.9% [26.3, 43.7] | 18.8% [12.6, 25.4] | 0.82 |
| **M trained by margin on this stream** | **47.8% [37.9, 58.1]** | **37.9% [30.1, 45.6]** | **30.6% [20.1, 42.0]** | **19.3% [13.6, 25.6]** | 0.43 |
| M trained on the shuffled stream | 13.5% | 10.4% | 1.4% | 1.0% | -0.29 |
| G, GloVe 6B 300d (reference, not built here) | 79.7% [71.5, 87.3] | 49.2% [41.7, 56.8] | 65.5% [54.9, 75.5] | 27.5% [21.0, 34.4] | 0.80 |
| chance | 12.5% | 12.5% | 2.8% | 2.8% | 0 |

C2: question and fact use different nouns for one thing. C3: at least one side says it without the noun ("Who looks after my health?" against "my physician is"). C1 (a shared word) is 98.1 to 99.5% for every code. K3 (character trigrams, as in claude-527): 14.7% and 13.4% at k = 8, 5.8% and 3.6% at k = 36. Readers that never see the question: 10.0 to 11.4% at k = 8.
   Per attribute, M at k = 36: C2 6 of 36 at 80% or more and 20 at 20% or less; C3 1 and 22. G at k = 36: C2 15 and 3; C3 1 and 16.
2. **Pairing on this stream is not clearly better than counting on it.** At k = 8 M is 3 points lower than K2 on noun synonyms, inside the intervals, and 7 points higher on verb paraphrases, just outside K2's interval; no paired test was run. At k = 36 the two are within 2 points. The trainer did learn its own task: on held-out pointer pairs the positive key ranks first among 8 negatives 94.0% of the time (63.1% before training). That skill does not transfer to M2's wordings.
3. **Published vectors from a corpus about 80 times larger do not reach the bar either.** GloVe (6B words of encyclopedia and news text, counts fitted by least squares, 300 reals, no softmax; it differs from our codes in corpus, domain, method and width, so corpus size is not isolated) gets noun synonyms to 79.7% among 8 and 65.5% among 36, and verb paraphrases to 49.2% and 27.5%. That is 29 to 35 points above our codes on noun synonyms and under half on verb paraphrases. No word-level code measured here separates the verb paraphrases.
4. **Two errors of mine in the ORDER, both caught before the recorded run.** (a) Words among the 256 most frequent got no vector, which left 69 of 397 census words on random codes (amendment 1; fixing it alone changed nothing, M2 against M1). (b) I wrote a softmax-loss reference arm S into the ORDER on the coordinator's bound. CHARTER 3.2 bars it. It was never run on the stream; the code is removed (amendment 3). There is therefore no softmax comparison, and this report cannot say what a softmax-trained word code would score.
5. **Development scored higher than recorded, again.** M4 on the 12 development attributes: 58.6% and 52.6% at k = 8. The first 12 attributes are the commoner ones.
6. **My predictions.** M at k = 8: C2 50 to 70% (missed low by 2 points), C3 30 to 50% (hit); at k = 36: C2 30 to 50% (hit), C3 15 to 35% (hit). "Not admitted" (hit). G above M on C2, 60 to 85% at k = 8 (hit).
7. **Deviations from the ORDER** (details in AMENDMENTS.md). M's settings came from the development sweep, not the ORDER's defaults: `--top 32`, 3 epochs, window 16. The margin 0.2 variant was dropped for the stop-list fix. The S arm was dropped. Amendment 3 and its edits to ORDER.md (including deleting my prediction "S within 5 points of M") were committed 21 seconds after the recorded census ended, not before as its heading first said; the census, its inputs and M's bars were not touched. The bootstrap tool was added after the census. The train record prints `min_gap` 16 where 17 (33 at window 16) was in force. Amendment headings 1 and 2 carry clock times a few minutes ahead of their commits. The ORDER said the decision after a KILL goes to the owner; the coordinator ruled instead (below) and the owner was told.
8. **Not done.** One seed of training (lock-free threads, not bit-reproducible; the vector file is pinned by hash). No contextual code: every code here gives a word one vector whatever its sentence. No reference with any model that reads the whole sentence. The recorded outputs are on Wick, not in the repository (hashes below). Fresh-context review of this REPORT: see the PR.
9. **Limits.** 48 templated attributes. Words, not the model's 4,096 sub-word tokens. One development sweep of four trainings chose the settings.

## Controls
- Leak check before training: no ask wording within 512 words of a statement frame of the same recorded attribute, either order (1 such pair for development attribute 1). Statement frames alone occur (36 of 755 recorded frames, 141 times), as ordinary English.
- Shuffled stream: the same training finds 162,538 pairs instead of 4,069,549, stays at chance on held-out pairs (12.1% then 10.9%), and its code sits at K0 on the census, within the 5 points ordered at k = 8 and at or under K0 at k = 36.
- Self-test: on a planted stream the trainer learns a pairing that counting at window 1 cannot see (M 100%, K2 at K0), and fails to on the shuffled stream.

## What this establishes
- By READ-MATH Prop 2.2 a wording can be recalled only through pairing, distribution or sub-word form. All three have now been measured at word level on real M2 wordings with softmax-free codes built from the project's stream: sub-word form 13 to 15% among 8, distribution 31 to 54%, pairing 38 to 48%. None is near a read's need.
- The gap is not the read (claude-526: the integer-dot read answers reworded questions at 98.4 to 100% when the features carry the rewording). No single vector per word measured here carries "looks after my health" to "physician". We read this as a property of the sentence and not of its words; no code that reads the sentence was run, so that reading is untested.

## Evidence
Wick `~/work/claude/c528/`: `rec1.jsonl` sha256 89d9e959…0216ca5, `rec1.stderr` b525b314…, `rec1.boot.txt` 922266e8…, `leak.json` 0519b96d…, `dev4.vec` (M) 4297c581…, `recMshuf.vec` fb31754a…, `glove/glove.6B.300d.txt` a12599d4…, development `dev1*`, `dev2*`, `dev3*`, `dev4*`, `devG*`. Census binary sha256 fb3e7079… (head d57ebfce); bootstrap binary 6362fa84… (head e3d7fd6a). Tokenizer a9fb13f7…, stream afaf9181…. Recorded census 20:17:53Z to 20:18:34Z, after amendment 2 was pushed (20:16Z).

## Decision for the program
- Word-level codes are closed as the feature source for paraphrase recall: counted (claude-527) and margin-trained (this unit). No variant is ordered.
- Coordinator ruling, 6 Dec 20:19Z (the program manager's call, not the owner's): paraphrase recall of told facts on real wordings is rung 4, and it waits until rung 3 passes. Rung 1 is not passed by its written bar; the ruling, made one minute after this KILL was reported, opens rung 2 on the claude-526 additive result, with the open gaps recorded in OPERATING-MODEL: the non-additive probe (82 to 89% against 95%), the bit read (39 to 85%), and the cost of about 430 dots per answer at 4,096 tokens. Next unit is rung 2: the integer-dot read inside the model as its long-range mixer, keys and queries from the trunk state, a margin signal, trained on text and measured against the count tables at equal tokens.
- What this unit adds to that plan: verb paraphrases are not supplied by any word-level code measured here, so they would have to come from keys the trained trunk computes over the sentence. Nothing measured so far shows a softmax-free trunk can learn such keys. Rung 2 and rung 3 will show it or not.

## Lessons
- A reference arm is still code on the path of the repository: check CHARTER 3 before writing any comparison into an ORDER.
- Check which test words a stop-list removes before training on it.
- A trainer's own held-out score (94%) says nothing about transfer; only the census did.
