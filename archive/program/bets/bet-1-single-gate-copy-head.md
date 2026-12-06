# Bet card: single-gate copy head (replaces the placeholder text of portfolio bet 1)

Drafted 5 Dec 2026 from claude-494 H0 (draft PR #4503) and claude-490 to 493. Numbers are from those REPORTs; the REPORTs win. Headline this serves: M2 blind complete correct replies, bar 52/128, best read 21/128 (claude-484). Nothing here changes that number.

## Finding (plain)
The copy is gated twice by the same small gate g (about 13% at the read where gold is first). g mixes the copy vote into the 64 coarse cells and again into the fine slots inside a cell. H0 removed only the first competition: forcing the coarse cell from a confident read gave the right cell on 20/21 elections (0/21 with the rule off), but greedy answers stayed 0/21, because inside the cell the fine head's own prior beats the gold slot, which holds the full copy vote (16 of the 21 losses). Four more losses come from the advancing-copy cursor, which votes other entries (gold gets 0). One was a gate miss.

Two further negatives bound the design:
- The rule cannot tell a real match from none: with both value entries removed it fired 24/24 (pass bar 2 or fewer), because after the k=8 sparsemax one entry always takes all the weight, so the top weight p1 is not a confidence.
- On ordinary text (4 sentences) it fired 4/4 and broke one correct token.

## Bet
One gate drives both levels (or a direct copy-token logit), so a correct read can win the token and not only the cell. Confidence comes from the unscaled score margin (best minus second, before sparsemax), not from p1. The advancing-copy cursor is reconciled with the picks. The gate is trained under the model's own integer gradients; no softmax, no matmul, integer sparsemax or bounded dot products only.

## Gates (revised after red team, verdict START WITH CHANGES; to be frozen in a new ORDER before any run)
Plain statement first: **step 0 is the sixth hand-built read-and-head probe on this checkpoint** (after A1, A1b, 491, 492/493, 494 H0), and it tests the output gate, not the model: the model's own read is still at chance (11/24) and the hand read used here is not available to it. **A KILL ends hand-built reads and heads on this checkpoint**; no second variant, and no next probe until the Stage 2 gate (about 19:00Z 5 Dec) has been read.

- **Primary PASS: margin separation.** The gate's confidence is the unscaled score margin (best minus second, integer, before sparsemax). Scored on **all elections including read misses**, not only gold-first. The margin threshold is fixed from TRAIN only and frozen before any scoring. PASS needs a stated separation between real-match elections and no-source controls: min(real margin) > max(control margin), or a rate fixed in the ORDER (proposal: control fires <= 2/24 and real elections fire >= 90%).
- **Secondary, restored bar: (d) >= 15/21** on gold-first elections, the H0-PROTOCOL bar (the earlier 12/21 loosened it after a 0/21 and is withdrawn). (d) alone cannot pass the bet, since 20 of 21 already put full weight on gold.
- **Fresh data.** New identities and a new template (longer name-to-value gap, rephrased question) that no earlier probe has opened. S21 TEST and blind M2 panels stay sealed.
- **KILL:** margin separation fails on fresh data, or (d) <= 6/21, or control fires > 8/24.
- **Dead zone, decided now:** (d) 7 to 14/21, or control 3 to 8/24, counts as KILL for this configuration. No retuning and no second variant; any follow-up is a new bet through the portfolio.
- **Ordinary text** (4 sentences) is reported only. At n = 4 it cannot fail the bet.
- **Direction lock check** for the ORDER: confirm the margin and any direct copy logit use only integer subtraction and addition, with no float scale or exp-style table.
- Only after a PASS: one trained-gate unit on a free Wick GPU, fresh panel, both fact orders, exchanged-answer control.

## Open limits
H0 set is the 21 gold-first elections of one template family; the S25 identities were seen in earlier research. The model's own read is still at chance (11/24), so even a passing head needs the native read from Stage 2 (bet 2) before it moves the blind M2 number. S21 TEST and blind M2 panels stay sealed.

## Cost
CPU first (hours). GPU only after the Stage 2 gate frees the card and Casey agrees.
