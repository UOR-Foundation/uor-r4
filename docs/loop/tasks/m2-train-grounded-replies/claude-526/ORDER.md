# claude-526 order — read harness, stage 2 second run: a verdict on the word-association read, a non-additive probe, and counted codes [claude]

GOAL LOCK (Casey, 6 Dec 2026 12:59 PM ET, verbatim): "when I say a frontier geometric languagemodel that can run locally on a laptop - THAT IS THE END GOAL / we need a working model first / then we make it frontier".

What this unit closes toward the working model: claude-525 left the long-range read without a verdict (reference reader broke on one seed; trained read 93.0 to 95.9% against 95%). The working chat model cannot be trained until one read design passes this rung. This unit gives the verdict, and tests the first thing real language needs that the first task did not have: a word whose meaning depends on its partner. Headline (M2 blind 21/128, bar 52/128) cannot move here. $0, CPU, minutes. No corpus training, no sealed panel.

This is the one changed design that claude-525's order allows. If the dot read misses again, that line closes.

## Tasks
- **DIALOG**, exactly as claude-525 (ORDER and amendments there), same held-out rule.
- **DIALOG-X (non-additive probe).** As DIALOG, except on the question side: the relation question word of class c, used with topic t, means relation (c + t) mod 8. No single question word names a relation; only the pair does. Statements are unchanged. Held-out question pairs cannot be answered by any reader that has not seen them (their meaning is not derivable), so on DIALOG-X the held-out-question categories are reported and gate nothing; the gating categories are: both seen, statement wording held out, multi-token, restated, not told.

## Readers
All share the store, the election rule (latest stored sentence at or above the threshold) and the copy rule of claude-525.
- **H-dot** (claude-525's trained read, unchanged rows and training).
- **H2** = H-dot plus **pair rows**: every unordered pair of question tokens addresses one of 2^14 rows by hash; pair rows are trained by the same count pass and margin passes and added to the question vector. Admission lines (READ-SURVEY section 6): (1) no published basis in this integer form; nearest is second-order (n-gram or conjunction) features; (2) content retrieval and a growing store yes; learns where to look by local pointer label; (3) nothing banned: per-token and per-pair integer rows, bounded integer dots in an in-context read; (4) store grows with context; (5) predicted to fail held-out pairs on DIALOG-X (by construction) and nothing else.
- **K2 (counted codes, no pointer label; READ-SURVEY 4.1 code source K2, read by dot and by XOR and popcount).** Each token's counted code is the sum of the fixed sign codes of the tokens within 8 positions of it over the training stream, divided by its count, minus the mean over tokens. A sentence or question vector is the sum over its tokens of the counted code, plus 4 x the token's own code for tokens seen fewer than 64 times in the training stream. No row is trained from the pointer label. Admission lines: (1) random indexing (Sahlgren 2005), TOEFL 64.5 to 72%; (2) content retrieval yes, growing store yes, nothing learns where to look except the counted codes; (3) nothing banned; (4) grows; (5) predicted to fail DIALOG-X and possibly DIALOG (topic and relation words share their neighbours).
- **H-oracle** (rows by hand, DIALOG only), **H-id** (nothing learned), **H-shuf** (H2 trained with shuffled pointer labels).

## The threshold (changed for every reader, the fix this unit is allowed)
After a reader's rows are final, one calibration pass over the training episodes changes nothing but records, per question, the labelled sentence's score (told) and the highest score among sentences that must stay under (later ones for told, all for not told). The threshold is the midpoint between the 1st percentile of the first and the 99th percentile of the second. The same rule sets the bit-read threshold. No threshold is trained by steps.

## Protocol
Seeds 20261128, 20261205, 20261206; development seed 7 for fixing constants, never reported as a result. Training draw and passes as claude-525 (one count pass, three margin passes, two at quarter step), then calibration. Test: fresh episodes, at least 200 scored per gating category, length and seed. Lengths 64, 512, 4,096.
Constants fixed before the recorded seeds and written into this order under "Constants" when fixed: code size, pair-row table size, K2 window and count cut.

## Bars (recorded before any run on the recorded seeds)
- **Instrument check:** H-oracle at least 95% told and not told on DIALOG at every length on every seed. If not, no verdict.
- **PASS (per reader, per task):** every gating cell has a Wilson 95% lower bound of at least 90%, and every gating category at every length is at least 95% pooled over seeds.
- **Controls, one-sided, per seed and length:** H-shuf told accuracy at most the question-blind rate + 10 points (the question-blind rate is the share of told questions whose gold sentence is the latest stored one); swap rate of a passing reader at most 5%.
- **Verdicts:**
  - H-dot or H2 passes DIALOG and H2 passes DIALOG-X: this read (rows per token and per pair, integer dot election, count-then-margin training) is the long-range read candidate for the working chat model; the next order is its constant-read address and its port into the model, then training.
  - Passes DIALOG, fails DIALOG-X: single-word association only; stated to the owner as not enough for language; next candidates are the survey's trained re-ranking read and an off-path softmax reference on DIALOG-X to see whether the task is learnable at all.
  - Fails DIALOG again: this line closes. Stated to the owner: a linear word association trained by local margin does not reach the bar even on an additive task.
  - K2 is reported under the same bars; a K2 failure with H passing means counting alone does not carry the paraphrase and the pointer label is needed.

## Limits, stated now
Those of claude-525 (closed synthetic inventory, value at the sentence tail, given sentence and question marks, about 430 reads per election at 4,096, training includes 4,096). In addition: the off-path softmax reference asked for by the survey is not run here; the instrument check stands in for "can the bar be met at all" on DIALOG only, and DIALOG-X has no hand-set reference. The sign-key delta memory and the trained re-ranking attention of the survey are not in this unit: the bit read of claude-525 (55 to 69%, 78 to 87% with hand-set rows) says sign keys of summed codes lose the match, and both designs depend on such keys; they enter only with a key that passes.

## Rivals this unit cannot separate
- Author-built task and reader. Protection: held-out pairs, the oracle, three controls, a fresh-context red team of this order before the recorded run.
- DIALOG-X is one kind of non-additivity (a shift by the partner). Passing it does not show general composition.
