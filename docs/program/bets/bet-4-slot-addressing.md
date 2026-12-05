# Bet card 4: explicit slot addressing inside the one model

Drafted 5 Dec 2026 by the PM. Owner ruling 5 Dec 15:23:47Z, "allow it": a read built inside the one model, trained end to end in geometry, is not the dropped D92/D93 reader line. Headline this serves: M2 blind complete correct replies, bar 52/128, today 21/128 (claude-484). Nothing here changes that number. The card is a proposal until the red team clears it; facts about the repo below are the PM's reading and must be checked by the lead.

**Lead:** a claude unit session (the coordinator spawns it), one open PR at a time. **Measurement owner:** antigravity (cover: deepseek), not claude. **Gate date:** a CPU result by Fri 11 Dec; no start gate on the Monday review (owner, 5 Dec 15:24Z).

## What the evidence says
Five hand-built reads over the same frozen checkpoint (claude-490 A1/A1b, 491 R1-R3, 492, 493, 494 H0, per the post-mortem) all hit the same wall: information about who did what is in the frames, but nothing in the model decides where to look when the question arrives, and the head's prior beats the copy. "Find the name in the question without a rule" is the part every probe left open.

## Hypothesis
If each fact is written, at write time, into a slot whose key is derived from the writer event (the actor and role, for example job or home), then at the answer position the question only has to select a slot by geometric nearest-key, not search the context for a name. One read chooses the slot; one gate copies it. Keys and the question's selector are trained under the model's own integer gradients; no scorer-side positions.

## Why not a variant
Bets 1 to 3 all keep the read at the answer position over frames and try to fix the read or the gate. This bet changes the data structure: the slot key is created when the fact is written, so selection becomes a nearest-key lookup over a handful of slots. It is still one model, trained end to end. If the lead cannot state in the first ORDER how this differs from the 512-byte additive writer line closed in D94 (codex-4414 to 4420) and from the claude-493 segment keys, the red team returns it.

## Design constraints
- Direction lock: no softmax, no matmul or MMA, no dense MLP. Slot selection is a bounded integer dot product or nearest-key distance (D94), top-k or integer sparsemax for weights.
- One native integer state, bit-identical replay (D85); no neural comparator (D28); no hand-supplied name positions at test time.
- Panels: a fresh template and fresh identities, both fact orders, an exchanged-answer control and a no-source control. DEV-test and the blind M2 panel stay sealed until the 18 Dec read.

## Gates (to be frozen in the lead's ORDER and red-team reviewed before any run)
- **Step 0, CPU, tiny scale, no pretrained trunk:** train the writer-keyed slot and selector on a synthetic job/home conversation family built from the project's own generators. PASS: slot selection correct on >= 90% of fresh-identity elections, both orders, and the exchanged-answer control flips the answer, no-source control selects nothing in >= 90%. KILL: < 70% selection, or control fires > 20%. The 70-90% band is a KILL for this configuration (no variants).
- **Step 1, only after PASS:** fine-tune on the real corpus slice and read on a fresh strict-heldout panel (12 pairs x 2 orders); then the blind read on 18 Dec if it clears bet 2's PASS bar of 20/24.
- Stop rule: one KILL ends this configuration; closing slot addressing as a mechanism is an owner decision (CHARTER 4.1).

## Controls
Count-table baseline over the same slots (lawful non-neural, CHARTER 4.4); a shuffled-key control; selection accuracy reported with the binomial interval (n of at least 100 elections at step 0 so one SD is under 5 points).

## Open limits
No claim yet that slot keys survive pretraining on real text, or that selection accuracy translates to complete replies; the gate and head issues of bet 1 still apply downstream. Budget: CPU only, 5 working days; GPU only after step 0 PASS and a free card.
