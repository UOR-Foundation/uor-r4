# claude-494 order (H0 run and KILLED; H1 not started) — a confident copy vote wins the coarse cell (M2 head unit) [claude]

M2, #2030. Headline targeted: R1 blind panel, today best **21/128** (claude-484), bar **52/128**. Not moved by this PR. This is a candidate bet for the M2 portfolio; the coordinator ranks it. Do not run H1 until it is ranked and Casey agrees. **Status 5 Dec:** H0 (CPU, no training) ran once under the coordinator's release (H0-PROTOCOL.md) and was KILLED; see REPORT.md. H1 is closed for this design; the follow-up is the single-gate copy head bet card.

## Basis (measured, negatives first)
- claude-492 A2-0: gold was in the sparsemax support 56/56, but the coarse-cell and greedy-token measures were 0/56 on both panels. The copy gate sat at about 13 %, support 6 to 8 picks wide, top weight at most about 39 %.
- claude-493 A3-0 diagnostic D-old-k*: with a fitted score scale the read puts all its weight on gold in 20 of 21 gold-first elections, and (c), (d) are still 0/21. A perfect one-entry read loses to the head's prior.
- Codex S50 to S54 (stack on main behind PR #4449 to #4453, merged or queued by Codex): copy-source transport reaches the gold slot; the 64-cell coarse choice then drops most answers (S50); a raw-versus-copy coarse competition decides it (S52); trained coarse credit doubled real greedy answers, 8/32 vs 4/32, with reciprocal gates still failing (S53); and real gradients that move 11,473 coarse coordinates did not change generated language (AR-014).
- claude-490 to 493: the read is not the blocker any more (averaged query 24/24, 32/32 in the two-entry contest; one-entry read 20/21 weight on gold).

## Mechanism (integer, no softmax, no matmul, no dense MLP)
Make the copy gate depend on the read's own confidence, and let a confident vote select its coarse cell directly instead of competing as a mixture.
1. Confidence c = top sparsemax weight (Q15) and the margin to the second pick, both already computed by the read.
2. Gate g' = clamp(g + kappa * c, 0, 32768), kappa an i16 (zero at start = today's model).
3. Cell selection: if g' >= tau, the coarse cell is the cell of the copied token's id (the head's fixed token-to-cell table); otherwise today's mixed coarse score. tau is a fixed constant in H0 and a clamped integer parameter in H1.

## Gates (pre-registered; panels as claude-492: strict heldout 24, Codex lexical_heldout32 DEV; S21 TEST and blind panels sealed)
- **H0 (CPU, zero training, Stage 2 stage3).** Take the claude-493 D-old-k* election set (fitted scale k* = 8, averaged keys, gold first). Apply the hard rule with kappa = 0 and tau = 0.9 * 32768 (fixed now), no other change. Measure (c) correct coarse cell and (d) correct greedy next BPE.
  - PASS: (d) at least 15 of 21 and, on a no-source control (the same prompts with the value entries removed, 24 elections), the rule fires in at most 2.
  - KILL: (d) 6 of 21 or fewer. The coarse cell is not the only head failure (the fine head or the value path also binds); stop and write the pivot.
  - Reported either way: (c) and (d) by election, and where each loss goes.
- **H1 (GPU, only after H0 PASS, ranking, and Casey's agreement).** Train kappa, tau and the coarse routing on both fact orders, integer hinge, no softmax. PASS: at least 3 of 12 complete correct second-fact greedy answers on strict heldout, ordinary NTP heldout (4 and 16 sentences) not worse than zero, no-source control fires at most 2/24. Then one blind read. KILL: 1 of 12 or fewer.

## Risk named in advance
A hard override can copy when it should not. The no-source control and ordinary NTP are gates, not diagnostics. A read that is right on one template (three articles, six names) may not carry to wording the model has not seen; H1's panel is identity-disjoint and the blind read is wording-new.

## Constraints
H0 on Wick CPU only, 4 pinned cores, nice 10; check for other GPU processes before any GPU step. Production files (`butterfly_rotor_v4.rs`) only in H1, feature-gated, own PR, after checking the NCQ stack's merge state. Codex branches untouched. Each unit pushes its protocol before its scorer and runs once.
