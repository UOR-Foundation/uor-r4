# Red team: bet 1, single-gate copy head (Skeptic)

Sources read: bet card, claude-490 and 491 REPORTs, claude-494 REPORT and H0-PROTOCOL (via PR #4503 head), skeptic post-mortem. The claude-492 and 493 REPORTs are not in the local clone; their content is taken from the 494 protocol (unverified). D94 text not opened (unverified).

## 1. "Why not a variant" is not true
This is the Nth read of one fixed object: the frozen Stage 2 checkpoint, a CPU scorer built by hand, the same S58 panels. Prior kin: A1 (positions given, 24/24), A1b (KILL, 4/24 aligned), 491 R1/R2/R3, 492 A2-0, 493 D-old-k*, 494 H0 (KILL, d 0/21, control 24/24). Step 0 is H0 with two edits (one gate, margin in place of p1). The card says the chain "ends after five probes", but the same card is the sixth. H0's own text says a KILL stops the line, and A1b's ORDER says "no second variant". The post-mortem already flagged the 490-493 chain as one idea refined repeatedly.

## 2. Thresholds
- d >= 12/21 is nearly uninformative. 20 of 21 elections already put full weight on gold, so any rule that forces the copy token will score about 20/21. The control is the real gate.
- Control <= 2/24 has no margin threshold behind it. The margin cut-off is a free parameter and the card does not say how it is fixed (unverified; not stated). With the cut-off picked after seeing scores, either bound can be hit.
- PASS was 15/21 in H0-PROTOCOL and is 12/21 here. That loosens the bar after a 0/21 result (the L-012 pattern).
- Dead zone: d 7-11 or control 3-8 gives no decision, and the "no second variant" rule leaves it undefined. Also "no change on ordinary text" rests on n=4 sentences and cannot fail meaningfully.

## 3. Leakage and selection
The 21 elections are the ones where the hand-built read already ranked gold first. The 35 misses are excluded, so the result is conditioned on read success. One template family, 3 heldout articles, 6 names. The panels have been read by at least six prior probes, and k*=8, tau and the window rules were set on this data. Needed: new identities and a new template (longer name-to-value gap, rephrased question) that no probe has opened. The margin threshold must come from TRAIN only and be frozen before any scoring. Keep S21 TEST and blind M2 sealed.

## 4. Hidden help
- The read is the A2-0 hand read: a 12-frame query window ending at L, keys from the 6 frames before the writer step, candidates with s_e-1 < L-11 (a rule that keeps out the passage frames that broke A1b), a running query mean, and k* fitted on TRAIN. The trained model's native read is 11/24 (chance), so the model will not have this.
- Elections are gold-first by selection.
- Step 0 can only test the output gate, not the model. Say so in the PASS wording.

## 5. Direction lock
Score margin (best minus second) is an integer subtraction, and a direct copy logit is an integer add. Both look compliant. Sparsemax and dot products appear bounded and integer (D94 not checked). Check that no float scale or exp-style table enters the gate or the logit.

## 6. Change and verdict
One change: make the primary PASS the separation of margin between real-match elections and no-source controls, scored on all elections (not just gold-first) from fresh identities. Fix the margin threshold from TRAIN, require min(real margin) > max(control margin) or a stated rate, and demote d to secondary. Restore the 15/21 bar or justify the change.

**Verdict: START WITH CHANGES.**
