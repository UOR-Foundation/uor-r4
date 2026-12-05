# claude-490 order — binding at the read position (Codex NCQ blockers, M2)

M2, #2030. Headline targeted: R1 blind panel, today best **21/128** (claude-484), bar **52/128**. This unit does not move R1 by itself. It is a gate that decides whether the next trunk read (Stage 2/3, claude-488) can reach the bar. If the gate fails, no GPU run follows.

## Which blocker first, and why
Codex's three blockers are (1) universal first-fact copying, (2) the sparsemax support barrier, (3) the 64-cell coarse head. The S58 same-passage receipts (see REPORT.md) show (1) is a symptom: the first-minus-second score offset is 9 to 40 times the binding contrast, and on identity-disjoint actors the binding contrast has the wrong sign in 7 to 8 of 12 passages. Removing the offset perfectly, per passage, scores 8 to 10 of 24 on strict heldout (chance is 12). So debiasing the key/ring geometry cannot pass; the signal that would be un-biased is not there at the read position. Blockers 2 and 3 only matter after that. Attack the missing binding first.

## Mechanism (project geometry only)
Codex S28 found the identity is recoverable at the actor-end frame (6/8 transfer pairs) and not at the read position (0/8). Test a read that uses the actor-end frame at both ends:
- key = unit quaternion u_w from the frozen actor-end frame at write time;
- query = the same map applied to the question's actor span, not the trunk state at the final position;
- score = bounded integer quaternion inner product of equal-norm vectors (D94: bounded integer dot product in an in-context KV read). Equal norms remove the magnitude path; subtracting the running mean query removes the common mode; each passage is scored in both fact orders so order is a symmetry, not a prior.
No softmax, no matmul/MMA, no dense MLP, no gold source index, no actor rule.

## Gates (pre-registered; exact binomial, n = 24 elections = 12 strict-heldout pairs x 2 queries)
- **A0 (CPU, done, no model run):** decomposition of Codex's S58 receipts. Result in REPORT.md.
- **A1 (CPU only, frozen UORBFY04 `672d5f37…`, one run, no training):** compute u_w and the question frame on the S55–S59 identity-disjoint panel, both fact orders, plus exchanged-answer control. PASS = at least 20/24 correct elections (p = 0.0008 under chance) and the same gold source in both orders for at least 10/12 pairs. KILL = at most 16/24 (p about 0.15, not distinguishable from chance), or the exchanged-answer control scores within 2 of the real one. 17 to 19 is reported as unresolved, not a pass.
- **A2 (GPU, only after A1 passes and Casey agrees):** hinge-trained read with both orders per passage, on Wick after Stage 2 releases the card (about 19:00 UTC). Scored on a sealed identity-disjoint panel, then one blind read of the integrated model.

## Stop rules
A1 KILL: write the pivot (L-008), say the frozen checkpoint never formed binding for new identities, and hand the finding to Stage 2 as a probe to repeat on the fresh trunk. No second variant of the same test. Three merged PRs with no headline change: stop.

## Constraints
No GPU or rented pod before A1 passes. Do not edit Codex branches or PRs. TEST panel stays sealed. Codex merges its own stack.
