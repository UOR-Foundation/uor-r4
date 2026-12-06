# ORDER: m2-train-grounded-replies, claude-527 (do counted token codes separate M2's own paraphrases?) [claude]

Lab: claude. Base: `983c4641`. GOAL LOCK (Casey, 6 Dec 2026 12:59 PM ET): "a frontier geometric languagemodel that can run locally on a laptop - THAT IS THE END GOAL / we need a working model first / then we make it frontier".

## Goal
Run READ-MATH test T1 on real, unsealed wordings: the 48 attributes of the M2 v4 training tables (`claude-511/trainer/src/gate0f_data.rs`, `ATTRS_V4` and its frames), tokenised by the project tokenizer. M2 headline 21/128, bar 52/128: not moved here.

## Ladder
- **Rung:** 1. Lowest unpassed rung: 1. Support work named by claude-526 as its blocker (features).
- **Closes:** every blind M2 loss is a question worded unlike the fact. claude-526 showed a softmax-free read binds reworded questions when the token features allow it. This measures whether features from corpus counts (no softmax, no paired data) carry M2's paraphrases.
- **Basis:** random indexing (Kanerva 2000, Sahlgren 2005; TOEFL synonyms 64.5 to 72%, chance 25%); READ-MATH Prop 2.2 (no evidence, no recall), Thm 6.1 and test T1 (J needs about 4.3 at N = 64), 4.6 (score token sets). Lean: not feasible (empirical census).
- **Gate:** below, fixed before any run on the recorded attributes.

## Codes under test (n = 4,096 sign bits per token)
- K0: a fixed random code per token id (only repeated tokens match).
- K2: sign of the centred count vector of the token's neighbours in the 250M-token training stream (`S250.tokens.u16`), window 4 each side, left and right kept apart, neighbour codes random, the 256 most frequent tokens not counted as neighbours.
- K2w: K2 with each count replaced by its excess over the count expected from frequencies, floored at 0, divided by the integer square root of the expected count.
- K3: sign of the sum of random codes of the token string's character trigrams.

## Elections
Stored: one statement wording (value removed) for each of k attributes, k = 8 and 36. Question: one ask wording of one stored attribute. Score of a stored statement: sum over question tokens of the largest bit agreement with any statement token, tokens in the 256 most frequent skipped. Highest score wins. Also reported with T1's per-coordinate weights on bundled span codes: cross-fitted J, positive-margin share, overdispersion and J/overdispersion.
Cells, by the gold pair: C1 question and statement share a counted token; C2 share none, both built from a noun frame; C3 share none, at least one side is a wording without the noun.

## Protocol
Attributes 0 to 11 are development only; choices above may be adjusted on them, then frozen in an amendment. Attributes 12 to 47 are recorded: four folds of 27 fit and 9 test attributes for the T1 weights; elections drawn with seeds 20261128, 20261205, 20261206; at least 2,000 elections per cell and k. No cell under 200 is scored. Inputs pinned by sha256. Planted defect: neighbour counts taken from a shuffled stream must put K2 at K0's level on C2 and C3, or the instrument is unsound and no verdict is drawn.

## Bars
- **ADMIT** a code: C2 and C3 each at least 95% at k = 36 (Wilson lower bound at least 90%) and J/overdispersion at least 4.3.
- **KILL** counted codes as the feature source: K2 and K2w both under 50% on C2 or C3 at k = 8. The report then says counting does not carry these paraphrases and what remains is codes trained by a margin on paired text at corpus scale, which the no-training rule must weigh.
- Between: reported per cell; one follow-up at most (margin training started from the counted codes).

## Predictions [mine, before any run]
K0: C1 above 95%, C2 and C3 near 1/k. K3: as K0 plus under 10 points. K2 and K2w at k = 36: C2 40 to 70%, C3 30 to 60%: between, not admitted.

## Limits
48 templated attributes, not open language. Values and sentence ends are given. An instrument outside a model (D92).

## Files in scope
`docs/loop/tasks/m2-train-grounded-replies/claude-527/**`, `docs/program/TRUNK-PLAN.md`.

## Stop and ask if
Any cost above $0; any sealed panel.
