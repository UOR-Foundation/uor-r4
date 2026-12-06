# ORDER: written-state-count-model, claude-529 (does a copy read on text carry a model past the three-token table?) [claude]

Lab: claude. Base: `e7e3b927`. GOAL LOCK (Casey, 6 Dec 2026 12:59 PM ET): "a frontier geometric languagemodel that can run locally on a laptop - THAT IS THE END GOAL / we need a working model first / then we make it frontier".

## Goal
Measure, at $0 before any CUDA build, how many bits a long-range copy read adds to the zero-layer rows model (Z22, 2,298,257 micro-BPB on DEV-tune) and to the three-token table (T3, 2,222,007), both from the same 250M tokens. No milestone number moves.

## Ladder
- **Rung:** 2 (opened by the coordinator's ruling of 6 Dec 20:19Z; rung 1 not passed by its written bar).
- **Closes:** Z22 sees four tokens and gives one reply to every prompt. This says whether a read that carries tokens from far back is worth bits on text, and whether a trained dot read beats exact addresses.
- **Basis:** `BASIS.md` (mixture is a distribution; bound; Kuhn and De Mori 1990); READ-MATH Prop 5.1.
- **Gate:** below, fixed before any run.

## Reads (tool `tool/`, crate `claude529-copy`)
Each target proposes one earlier token of its own record, within 64, 512 or 4,096 tokens.
- **E** (instrument reference): the longest exact suffix match, up to 32 tokens, nearest first.
- **D** (trained): key = unit sum of rows for a candidate and the 8 tokens before it; query = the same for the 8 tokens before the target; 8-bit vectors, integer dot, best token wins. Trained on the 250M stream, candidates up to 4,096 back, by a hinge on cosine (the best candidate holding the true token must beat the best holding another by 0.2); last 500 records held out. **D0**: the same read untrained.
- **ED**: per bucket, whichever of the two votes did better on the other half.
Mixing: mass = (1 - l) x base mass + l x [vote is the true token]. l is one of 67 constants per bucket of context-only features (E: match length and distance; D: score and lead), chosen by grid search on the records of the other parity. No softmax, no exponential.

## Protocol
1. Tests and `selftest` on Wick.
2. Development on the held-out stream records only, at most 3 trainings: defaults (64 wide, 8 back, 30M examples); 128 wide; 16 back. Choice by held-out copy rate, frozen in AMENDMENTS.md with the read file's sha256 before step 3.
3. Recorded, once: `eval` on DEV-tune with bases T3 and Z22 (tapes of claude-506 and claude-521, pinned by sha256); every tape scored by `claude500-q0 tally`, paired against T3 and Z22.
4. Controls, same run: D0 in place of D; candidates taken from another record (ED on Z22). If that foreign gain is 10% or more of the real gain, it is added back to the score before BUILD is read.

## Bars (integer micro-BPB, all records, window 4,096)
- **BUILD:** Z22 with the best of E, D, ED scores below T3 and the paired band against T3 lies below zero. Then the next ORDER builds that read into the trainer.
- **READ ADDS:** ED on Z22 better by 5,000 or more than both E and ED made with D0, bands below zero. If not, training the dot read adds nothing over exact addresses on text and the build, if earned, uses exact addresses.
- **KILL:** the best arm gains under 20,000 on Z22. Then a copy read is not what rung 2 needs; the owner is told.
- **Between:** reported, all three arms; no variant ordered.
Also reported: gains at 64 and 512, the bound, copy rates.

## Predictions [mine, before any run]
E on Z22: 60,000 to 160,000. ED over E: 5,000 to 30,000; over ED with D0: under 10,000. BUILD: 60%.

## Limits
A census on tapes, not a model: weights are fitted on DEV-tune halves. Integer dots over stored keys are the D94 in-context read; training is in floats, as claude-528. D's keys are token windows, not trunk state. E is an instrument, not a product reader (D92/D93). One seed.

## Cost
$0, Wick CPU. No sealed panel read.

## Files in scope
This folder, `docs/program/TRUNK-PLAN.md`, `docs/program/OPERATING-MODEL.md`.

## Stop and ask if
Any cost; any sealed panel; a fourth training; a tape hash differs.
