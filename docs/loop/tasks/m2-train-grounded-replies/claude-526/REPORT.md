# claude-526 report — the dot read passes the additive task; pair rows fail the non-additive probe; the bit read fails [claude]

Headline: **M2 blind complete correct replies, 21/128 (claude-484), bar 52/128. Not moved.** No model was trained on text, no corpus or sealed panel was read, $0 (4 CPU cores, 8 min 56 s). Evidence: `evidence/run1.jsonl` (1,188 lines, sha256 ce4f5bf954ec8bc7…), `evidence/run1.stderr`. Seeds 20261128, 20261205, 20261206. Harness head 4e95ab63.

Verdict by the rule recorded in the ORDER: **"H-dot or H2 passes DIALOG, H2 fails DIALOG-X: single-word association only."** Rung 1 is passed on the additive task and failed on the non-additive probe.

## Negatives first
1. **The non-additive probe fails.** On DIALOG-X (a relation question word means a different relation depending on the topic word beside it), H2 (the dot read plus trained pair rows) reaches, pooled over seeds at 64 / 512 / 4,096 tokens:
   - told, a competing fact of the same name and topic is stored, question pair seen in training: 89.3 / 87.8 / 82.4% (lowest seed 79.1 / 77.3 / 66.1). Bar 95%.
   - not told, same competitor stored: 89.7 / 84.7 / 75.0% (lowest seed 77.7 / 67.7 / 46.4).
   - told, seen pairs, all: 93.6 / 91.3 / 84.1%. Not told, all: 96.8 / 92.4 / 77.8%.
   - question pairs never seen in training: 7 to 17%. This is expected by construction: a pair row holds nothing for a pair it never saw, and the task gives no other evidence for it.
   The probe itself is valid: the read without pair rows gets 38.3 / 34.9 / 27.2% on the competitor cell (the rule needed under 80%), and the hand-set reader gets 99.3 to 100%, so the task is answerable by this read form with the right rows. The trained pair rows do not get there in 16 passes.
2. **The bit read fails.** H-ham (XOR and popcount on the sign bits of the same summed vectors): told 85 / 67 / 39%, not told 75 / 49 / 14%. The form that needs no multiplies does not work on summed codes. READ-MATH predicts this (a bundled multi-token key loses the margin); its remedy, scoring token sets, was not run.
3. **Counted codes (K2) fail**: told 61 / 28 / 10%, not told 3.5 to 9%. In this generator a question word and its statement synonyms never share a window, so counting has nothing to count. No conclusion about counted codes on real text follows.
4. **Cost of one answer.** One election reads every stored sentence: up to 427 to 435 dots of 4,096 integers at 4,096 tokens. No constant-read address was tested.
5. **The training rule and the threshold were changed after claude-525**, on development seed 7, before any recorded seed ran (ORDER amendments, 18:50Z): calibrated threshold in place of a trained one; fresh episodes in every pass; no row for a token seen in fewer than 64 training questions. The last two fix memorisation, which is what held claude-525 at 93 to 96%. This is the second design round on the same task by the same author.
6. **Not run:** an off-path softmax reference; the survey shortlist (rotor-bound Hamming keys, sign-key delta memory, re-ranking integer attention); the READ-MATH specs H-A, H-B, H-C; the T1 paraphrase census on real wordings. No fresh-context review of this REPORT yet.

## What passed (DIALOG, the additive task)
H-dot, every category, every length, every seed. Bar: Wilson 95% lower bound at least 90% per cell and at least 95% pooled.

| length | pooled range over categories | lowest single-seed cell | lowest Wilson lower bound | not told |
|---|---|---|---|---|
| 64 | 99.5 to 100% | | | 99.9% |
| 512 | 99.4 to 99.8% | | | 99.7% |
| 4,096 | 98.4 to 98.9% | 97.5% (restated) | 95.7% (both wordings held out) | 98.7% |

Categories: both wordings seen, held-out question pair, held-out statement pair, both held out, multi-token values, restated, not told. Held-out wording pairs score the same as seen ones. H2 also passes DIALOG (98.1 to 99.7%, lowest lower bound 94.3%).

Instrument and controls:
- H-oracle (rows set by hand): 99.5 to 100% on DIALOG. The harness is sound this time (claude-525: 68.9% on one seed).
- Swap control (another question of the same episode in place of the real one): the original gold sentence is still elected 0.0 to 0.2%.
- H-shuf (pointer label moved to a random sentence) told accuracy against the question-blind rate (gold is simply the latest stored sentence), at 64 / 512 / 4,096: seed 20261128 10.0 / 5.4 / 2.0 against 37.6 / 9.9 / 1.7; seed 20261205 35.6 / 11.3 / 3.2 against 39.8 / 9.3 / 1.8; seed 20261206 33.6 / 12.4 / 3.4 against 37.7 / 9.9 / 2.0. All within the allowance of 10 points.
- H-id (no trained rows, only repeated tokens match): told 26 to 28 / 15 to 19 / 6 to 8%.

## What this does and does not show
- Shown: a read made of one trained row per token over fixed sign codes, one bounded integer dot per stored sentence, latest-above-threshold election and a copied value, trained by counting plus a local margin rule with no softmax, answers a question worded differently from the fact, including word pairs it never saw together, out to 4,096 tokens, with multi-token values, restated facts, and silence when not told.
- Not shown: that this works on language. The task is a closed synthetic inventory with clean synonym sets, disjoint question and statement vocabularies, given sentence boundaries, values at the end of the fact, and training that includes length 4,096. Slots are additive. Where meaning depends on a word's partner, the trained read fails (negative 1). Real language has that everywhere.
- Per READ-MATH (PR #4616): a read only reweights what the features separate. Here the features were given (one fixed code per word, synonym structure learnable from pairing). On the real trunk the features fail the paraphrase test at native positions (claude-499, claude-504). So the open question is on the feature side, not in another read variant.

## Decision for the program
- No further variant of this read is ordered on this task.
- The dot read stays as the candidate read form. It is not adopted as the working model's read: the ORDER made adoption conditional on the interaction probe, and the probe failed.
- Next order (claude-527): the representation side on real, unsealed wordings. (a) READ-MATH test T1, the paraphrase information census, on token-level codes and on this unit's trained rows, over unsealed M2 dialog wordings; (b) a margin-trained sign code (Norouzi 2012, Wieting 2016 form) as the geometric training signal, judged by T1 before any read is run on it; (c) scored token sets in place of a summed key for the bit read. $0, CPU or Wick. No corpus training.
- If T1 fails for every geometric code that can be built without softmax, the report will say that this route to a read does not work.

## Lessons
- Replaying the same training episodes lets per-token rows memorise names and values; draw fresh episodes each pass and give rare tokens no row.
- A threshold shared by all readers must be calibrated on held-out scores, not trained by fixed steps.
- A control's reference must be the rate a reader gets with no access to the controlled input (here the question-blind rate).
