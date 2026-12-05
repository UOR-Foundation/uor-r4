# Bet card: single-gate copy head (replaces the placeholder text of portfolio bet 1)

Drafted 5 Dec 2026 from claude-494 H0 (draft PR #4503) and claude-490 to 493. Numbers are from those REPORTs; the REPORTs win. Headline this serves: M2 blind complete correct replies, bar 52/128, best read 21/128 (claude-484). Nothing here changes that number.

## Finding (plain)
The copy is gated twice by the same small gate g (about 13% at the read where gold is first). g mixes the copy vote into the 64 coarse cells and again into the fine slots inside a cell. H0 removed only the first competition: forcing the coarse cell from a confident read gave the right cell on 20/21 elections (0/21 with the rule off), but greedy answers stayed 0/21, because inside the cell the fine head's own prior beats the gold slot, which holds the full copy vote (16 of the 21 losses). Four more losses come from the advancing-copy cursor, which votes other entries (gold gets 0). One was a gate miss.

Two further negatives bound the design:
- The rule cannot tell a real match from none: with both value entries removed it fired 24/24 (pass bar 2 or fewer), because after the k=8 sparsemax one entry always takes all the weight, so the top weight p1 is not a confidence.
- On ordinary text (4 sentences) it fired 4/4 and broke one correct token.

## Bet
One gate drives both levels (or a direct copy-token logit), so a correct read can win the token and not only the cell. Confidence comes from the unscaled score margin (best minus second, before sparsemax), not from p1. The advancing-copy cursor is reconciled with the picks. The gate is trained under the model's own integer gradients; no softmax, no matmul, integer sparsemax or bounded dot products only.

## Gates (to be fixed in a new ORDER, red-team reviewed, before any run)
- Step 0, CPU, no training, frozen checkpoint: the single-gate head with margin confidence, same 21 elections. PASS: (d) >= 12/21 and no-source control firing <= 2/24 and no change on the ordinary-text check. KILL: (d) <= 6/21 or control fires > 8/24. Stop rule: no second variant after a KILL.
- Only after a PASS: one trained-gate unit on a free Wick GPU, fresh strict-heldout panel, both fact orders, exchanged-answer control.

## Why not a variant
It changes the part the evidence points at (the output gate), not the read, which A1 and R1/R3 show is solvable with given positions. Five CPU probes ran on this checkpoint on 5 Dec; this bet is the last one the post-mortem pattern allows without a trained component.

## Open limits
H0 set is the 21 gold-first elections of one template family; the S25 identities were seen in earlier research. The model's own read is still at chance (11/24), so even a passing head needs the native read from Stage 2 (bet 2) before it moves the blind M2 number. S21 TEST and blind M2 panels stay sealed.

## Cost
CPU first (hours). GPU only after the Stage 2 gate frees the card and Casey agrees.
