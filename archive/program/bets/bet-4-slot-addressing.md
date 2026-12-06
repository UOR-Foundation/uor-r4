# Bet card 4: explicit slot addressing inside the one model

Drafted 5 Dec 2026 by the PM. Owner ruling 5 Dec 15:23:47Z, "allow it": a read built inside the one model, trained end to end in geometry, is not the dropped D92/D93 reader line. Headline this serves: M2 blind complete correct replies, bar 52/128, today 21/128 (claude-484). Nothing here changes that number. Red team verdict: START WITH CHANGES (docs/program/bets/bet-4-redteam.md); this revision applies its single change.  facts about the repo below are the PM's reading and must be checked by the lead.

**Lead:** a claude unit session (the coordinator spawns it), one open PR at a time. **Measurement owner:** antigravity (cover: deepseek), not claude. **Gate date:** a CPU result by Fri 11 Dec; no start gate on the Monday review (owner, 5 Dec 15:24Z).

## What the evidence says
Five hand-built reads over the same frozen checkpoint (claude-490 A1/A1b, 491 R1-R3, 492, 493, 494 H0, per the post-mortem) all hit the same wall: information about who did what is in the frames, but nothing in the model decides where to look when the question arrives, and the head's prior beats the copy. "Find the name in the question without a rule" is the part every probe left open.

## Hypothesis
Keys come from model state, not supplied fields. The writer key is read from the model's own state at the writer position, the question key from its state at the question position, same trainer, integer gradients. At the answer position the question key selects a slot by nearest-key (bounded integer dot or distance) and one gate copies it. No generator-supplied actor, role or name positions at train or test time (those would be the dropped D92/D93 reader).

## Why not a variant
Closest prior work: address-cells.md (nearest-address placement), route-read.md (address-routed read), claude-493 segment keys (killed: the model wrote an entry every step), D94's 512-byte additive writer (closed by freeze, not by measurement). Difference to state in the first ORDER: keys are learned functions of the writer and question positions' state, selection is over k typed slots, and the control is a hash(name, role) baseline. This is the fourth framing of name-to-fact binding; a KILL closes this configuration only.

## Design constraints
- Direction lock: no softmax, no matmul or MMA, no dense MLP. Slot selection is a bounded integer dot product or nearest-key distance (D94), top-k or integer sparsemax for weights.
- One native integer state, bit-identical replay (D85); no neural comparator (D28); no hand-supplied name positions at test time.
- Panels: a fresh template and fresh identities, both fact orders, an exchanged-answer control and a no-source control. DEV-test and the blind M2 panel stay sealed until the 18 Dec read.

## Gates (frozen in the lead's ORDER, red-team reviewed before any run)
- **Step 0, CPU, no pretrained trunk:** k slots (state k; chance 1/k) on a synthetic job/home family. Train on generator A; evaluate on a held-out generator B written by another lab and sealed before training. Two seeds. PASS wording: this tests only whether integer gradients train a key and selector, not text. PASS: lower 95% bound >= 80% slot selection on fresh identities, both orders, at n >= 100 per seed, in both seeds; exchanged-answer control (swap slot content, selection unchanged) flips the answer; no-source control selects nothing (lower bound >= 80%); a no-actor-field ablation stays within 10 points. Hash(name, role) baseline must score clearly below the model, otherwise nothing was learned. KILL: upper 95% bound < 80% in either seed, or any control fails. A band in between is not a result: add n to 400 once, then decide.
- Determinism: tie-break, slot allocation and eviction specified in the ORDER and bit-identical across GPU/CPU (D85).
- **Step 1, only after PASS:** fine-tune on a real corpus slice, FIT sheet (CHARTER 4.5) before any claim, read on a fresh strict-heldout panel (12 pairs x 2 orders, PASS >= 20/24, KILL < 17/24 as bet 2); blind read 18 Dec on the registered bar 52/128. PORTFOLIO bet 4 rows follow this card.
- Stop rule: one KILL closes this configuration; closing slot addressing as a mechanism is an owner decision (CHARTER 4.1). Reads go in docs/program/panels.md.

## Controls
Count-table baseline over the same slots (lawful non-neural, CHARTER 4.4); a shuffled-key control; selection accuracy reported with the binomial interval (n of at least 100 elections at step 0 so one SD is under 5 points).

## Open limits
No claim yet that slot keys survive pretraining on real text, or that selection accuracy translates to complete replies; the gate and head issues of bet 1 still apply downstream. Budget: CPU only, 5 working days; GPU only after step 0 PASS and a free card.
