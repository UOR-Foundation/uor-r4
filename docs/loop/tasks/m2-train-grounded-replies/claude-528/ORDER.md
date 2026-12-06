# ORDER: m2-train-grounded-replies, claude-528 (do word codes trained by a margin on pointer pairs carry M2's paraphrases?) [claude]

Lab: claude. Base: `08edd5dd`. GOAL LOCK (Casey, 6 Dec 2026 12:59 PM ET): "a frontier geometric languagemodel that can run locally on a laptop - THAT IS THE END GOAL / we need a working model first / then we make it frontier".

## Goal
One bounded run: train one vector per word by a cosine margin on pointer pairs of the 250M-token stream, and judge it by the claude-527 census, unchanged. M2 headline 21/128, bar 52/128: not moved here.

## Ladder
- **Rung:** 1 (feature side of the read; coordinator ruling 6 Dec 19:26Z: a bounded code run is a rung-1 mechanism test, not model training). Lowest unpassed rung: 1.
- **Closes:** every blind M2 loss is a question worded unlike the fact. claude-527 killed counted codes (C3 31 to 33% among 8). By READ-MATH Prop 2.2 pairing is the one evidence source left. This measures it.
- **Basis:** Wieting et al. 2016 (summed word vectors, triplet hinge on cosine); Norouzi et al. 2012; READ-MATH Prop 2.2, Thm 6.1, test T1.
- **Gate:** below, fixed before any training.

## Code under test
M: a pointer pair is a position t whose word x (not among the 2,048 most frequent) last occurred 17 to 512 words earlier at j. Query: the words in the 8 before t. Positive key: the words within 8 of j, never x. Negatives: the same windows at 8 random positions. The 256 most frequent words are left out and get no vector (they keep K0's code, counted). A window is the sum of its word vectors (256 reals); loss max(0, 0.4 - cos(q, k+) + max cos(q, k-)); plain SGD, 8 threads, lr 0.05 falling to 0.005. No softmax. The trainer never reads the M2 tables. For the census a vector becomes 4,096 sign bits by a fixed random projection.
References, off the path, same census (S, a softmax-loss reference, was struck by amendment 3, committed just after the recorded census and never run on the stream: CHARTER 3.2; my prediction "S within 5 points of M" was deleted with it): G, published GloVe 6B 300d vectors (no training here); K0, K2, K2w, K3 of claude-527.

## Protocol
1. `leak` on the stream before training: ask wordings and statement frames (any 1 to 4 words as the value). If one of each for the same recorded attribute lie within 512 words, either order, even once, no ADMIT may be drawn and the result is reported as contaminated.
2. Development, attributes 0 to 11 only, at most 4 hinge trainings: defaults; 3 epochs; margin 0.2; window 16 (gap then 33 to 512). Choice by the mean of C2 and C3 at k = 8, frozen in AMENDMENTS.md with every development number.
3. Recorded, attributes 12 to 47, once: census of claude-527 amendment 2 (window 8, k = 8 and 36, seeds 20261128, 20261205, 20261206, core-word score, bootstrap over attributes) with M and G.
4. Planted defect: M trained at the frozen settings on the shuffled stream must sit within 5 points of K0 on C2 and C3 at k = 8 and 36 (recorded attributes and seeds), or no verdict is drawn.
Inputs and outputs pinned by sha256. Lock-free threads: not bit-reproducible; the vector file's hash is recorded.

## Bars
- **ADMIT** M: C2 and C3 each at least 95% at k = 36, attribute-bootstrap lower bound at least 90%, and J over overdispersion at least 4.3 on held-out attributes.
- **KILL:** M under 50% on C2 or C3 at k = 8.
- **Between or KILL:** reported per cell. No variant is ordered. The REPORT then says no softmax-free feature source built from this stream carries M2's paraphrases, states where G lands, and the decision goes to the owner.

## Predictions [mine, before any run]
M at k = 8: C2 50 to 70%, C3 30 to 50%; at k = 36: C2 30 to 50%, C3 15 to 35%. Not admitted.  G above M on C2 (60 to 85% at k = 8).

## Limits
48 templated attributes. Words, not the model's 4,096 sub-word tokens: a pass still leaves composing word codes from pieces untested. An instrument outside a model.

## Cost
$0, Wick CPU. Cap $20. No sealed panel is read.

## Files in scope
`docs/loop/tasks/m2-train-grounded-replies/claude-528/**`, `docs/program/TRUNK-PLAN.md`.

## Stop and ask if
Any cost above $0; any sealed panel; a fifth training.
