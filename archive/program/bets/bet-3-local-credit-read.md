# Bet card 3: train the native read with a local rank-margin loss (F2)

Drafted 5 Dec 2026 by the bet 3 lead (claude), at the PM's direction. Replaces the placeholder text of PORTFOLIO bet 3. Headline this serves: M2 blind complete correct replies, bar 52/128, best blind read 21/128 (claude-484). Nothing here moves it; it tests the one step every earlier probe skipped. Pre-registration is in `docs/loop/tasks/m2-train-grounded-replies/claude-499/ORDER.md`. Numbers cited are from the REPORTs named, which win over this page.

**Lead:** claude (bet 3 thread). **Measurement owner:** the sealed panels were built by fresh-context builders (hashes only, `docs/program/panels.md`); the first read is scored by the same fixed binary and recorded there. A different lab re-runs the one read before any PASS is quoted. **Gate date:** CPU result as soon as the instrument gate passes; no calendar wait (owner, 5 Dec 15:24Z).

## Finding this builds on (plain)
- The identity of an actor is in the trunk frames, and a hand-built averaged read finds it on identity-disjoint names (claude-491 R3, claude-492: 24/24 and 22/24 on the old checkpoint). The model's own native `kv_score` read sits at chance, 11 to 12/24 (claude-490 D3, claude-491).
- Training the native read through next-token gradients does not reach Wq/Wk: zero gradient on all 22,528 coordinates, and integer AdamW moved weights in 48/72 trials but changed the loss in 0/72 (NCQ S35/S38/S45/S46, #4444). That was measured through sparsemax and the top-k, on an older checkpoint.
- Stage 2's own probe is not helping: probe479 at s250 reads 573 per mille against its permuted-label maximum of 580 (centroid 607), short of the 800 gate (Wick, 5 Dec 18:50Z). So bet 2 is likely a KILL, and the read may have nothing to read at the native positions. That is the first thing this bet measures.

## Hypothesis
Wq and Wk of the native read can be trained to pick the gold fact on **unseen identities and an unseen template**, with no positions given, if the credit comes from a local loss on the score itself (integer rank-margin hinge of the gold entry against every rival entry, on the exact `kv_score` before top-k and sparsemax), instead of from the next-token loss through sparsemax.

## Why this is not another variant
Every earlier unit in this line (claude-490 A1/A1b, 491 R1 to R3, 492 A2-0, 493, 494 H0) is a hand-built read over frozen frames; none trained a parameter. This bet trains the model's own Wq and Wk and scores the model's own read. It differs from bet 4 Step 1a (#4520) in what is trained and where it reads: bet 4 trains typed slot keys taken from the writer event and selects a slot; this bet leaves the native entries, keys, top-k and sparsemax as they are and trains only the two projections. Both bets share the local-credit idea; a PASS in either is evidence for F2 of the gap analysis. It is bounded: one run per seed, a stated ceiling probe, and no second variant after a KILL.

## What can be learned either way (two stages)
1. **Ceiling probe (diagnostic, offline float allowed, D37).** On the same cached 64-coordinate frames, fit an unconstrained bilinear map (and a diagonal one) on TRAIN identities and score fresh identities. If this fails, the information is not at the native read's positions and no integer training can help: the bet closes on **information**, names Stage 2's trunk, and no integer run is spent.
2. **Integer local-credit training.** The project's integer lazy-sparse AdamW (arm A) on Wq and Wk of the read only, trunk, values, gate and head frozen. Arm B (the discrete exact-move search that built M1) runs only if arm A cannot fit TRAIN.

The strongest negative is "ceiling passes, arm A cannot fit even TRAIN": the credit route fails even with an exact local loss.

## Gates (frozen in claude-499's ORDER before any run; red-team reviewed)
Read once per seed on sealed fresh panels: STRICT-FRESH-24 (new identities, S25 sentence form) and REPHRASED-FRESH-32 (new identities and a new template). Native read = query at the assistant end, entries as the model writes them, no position given. Chance is 12/24.
- **PASS (all):** native gold-first >= 20/24 on strict-fresh with >= 10/12 order pairs right in both orders; >= 22/32 on rephrased-fresh; shuffled-name control <= 15/24; shuffled-label training control <= 15/24; Wq/Wk moved on at least half of their coordinates and TRAIN-val accuracy reported.
- **KILL:** <= 16/24 strict-fresh, or <= 15/32 rephrased-fresh, or shuffled-name >= 17/24, or the ceiling probe (butterfly-class map at the native positions) < 17/24 on strict-fresh. A KILL closes this configuration only. Closing the in-context read as a mechanism is an owner decision (CHARTER 4.1).
- **Unresolved 17 to 19/24 (no KILL clause hit):** exactly one more seed with different TRAIN identities, decided now; a second unresolved result is a KILL.
- **Optimizer failure:** TRAIN-val accuracy < 90% for arm A after the budget, then arm B once; if both fail while the ceiling passes it is reported as a credit-route failure, not as a read failure.
- Strict panels at n = 24 have a binomial SD of 2.4; one panel read is a pivot-note trigger (CHARTER 4.4), not a decisive run (4.3). A PASS needs the second seed and the second lab's re-run before it is quoted.

## After a PASS (not part of this gate)
Feature-gated integration of the trained read into UORBFY04, a blind read of the saved model on the sealed 128-pair panel, and bet 1's head so a correct read becomes an answer. A trained read alone does not move 21/128.

## Direction lock check
No softmax (the hinge is on integer scores), no matmul or MMA, no dense MLP; `kv_score` is the bounded integer dot D94 allows; Wq and Wk stay `ButterflyLinear`. No gold index, name position or typed field at test time.

## Open limits
One template family in TRAIN plus three more, so cue shortcuts are cheap; the fresh template is the check. The ceiling probe is offline and float and counts as a probe only. Wick CPU, 4 pinned cores, nice 10; the GPU belongs to Stage 2 and to Shannon's jobs. No rented pod.
