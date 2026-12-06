# UOR-R4 research portfolio toward the M2 decision (draft v1, 5 Dec 2026)

Headline all bets serve: **M2 blind complete correct replies, bar 52/128, best recent read 21/128.** All bets obey the direction lock (geometry only, no softmax, no matmul/MMA, no dense MLP; D94 bounded integer dot products and integer sparsemax allowed). Compute: Wick RTX 4090 at $0, one GPU job at a time; no rented pods (D94 freeze). Source of the ranking: the independent skeptic post-mortem ([POSTMORTEM-M2.md](POSTMORTEM-M2.md)) plus the live PR state; the single open scientific question is **credit assignment: can the project's integer optimizer train a native read that binds a name to its fact on unseen identities, with no positions supplied?** Probes with hand-supplied positions (R1/R3) show information exists; the model's own read is still at chance (11/24).

> **State at 5 Dec 2026 21:15Z:** bets 1 to 4 below all closed their first gates negative (see [STATUS.md](STATUS.md)). The cards are kept as the record. Current work is set by [PIVOT-2026-12-05.md](PIVOT-2026-12-05.md) (option 3) and ranked against the gap map in [ARCHITECTURE-GAP-ANALYSIS.md](ARCHITECTURE-GAP-ANALYSIS.md) section 3: G1 (credit to the read and a head that honours it) is served by write-time slots; G2 (language-modelling quality at scale, never measured) by the quality gate [bet Q](bets/bet-q-quality-gate.md); G5 (fast serving) by Workstream E. Pods are allowed with notice (D95), which supersedes the "no rented pods" lines below.
> **6 Dec 2026 05:40Z:** P2 of the trunk plan (session rows, a computed address for told facts) is closed as an M2 lever: claude-511 stopped, claude-512 stopped at its coverage gate, claude-513 census FAIL, all at $0 (PR #4579, [TRUNK-PLAN.md](TRUNK-PLAN.md) "P2 result"). The next M2 unit is a trained in-context read with a frozen trunk, owned by the chief architect, pre-registered and red-teamed before any run.
>
> **6 Dec 2026 06:30Z:** That unit's ceiling probe (claude-514) is a KILL by its recorded rule at $0 (PR #4584): the swapped-question control stays 31 points above chance. The trained read of claude-468 already wins the same sentence elections at 91 to 92% on seen wordings, so the M2 blind gap is transfer to unseen wordings, not election. **The M2 read line is paused and waits on trunk quality** (P0, P4, the claude-508 arms); the transfer question is first in line once a context-row trunk is frozen.

## Ranked bets

### 1. Single-gate copy head, confidence from the score margin (revised 5 Dec after H0)
- **Lead:** claude (the M2 line thread drafts the ORDER). **Measurement owner:** as below.
- **Evidence (claude-490/491/492 line, 5 Dec, PM-relayed; check against the reports):** an averaged-frame query picks the right fact 24/24 strict and 32/32 rephrased, and a one-entry read can put all its weight on gold. Coarse-cell and greedy answers are still 0/21, because the coarse head's prior beats a copy gate of about 13% every time. NCQ AR-013 reached the same place from the other side ("hierarchical coarse selection blocks most answers"). So the binding blocker on this evidence is the output head and gate, not the read.
- **H0 result (claude-494, PR #4503, relayed; check the report):** the hard-rule coarse copy is KILLED. It reached the right coarse cell 20/21 but the right token 0/21, because the copy is gated twice by the same g of about 13%, into the coarse cells and again into the fine slots. It also fired on 24/24 no-source controls, so any next version needs the no-source control as a gate.
- **Red team (5 Dec, [bet-1-redteam.md](bets/bet-1-redteam.md)): START WITH CHANGES.** Step 0 is the sixth hand-built CPU read of the same frozen checkpoint; "why not a variant" does not hold as written. Required before any run: (1) PASS becomes margin separation between real-match and no-source elections, scored on all elections including misses, with the threshold frozen from TRAIN only; (2) restore the 15/21 bar or justify loosening it; (3) fresh identities and a new template, S21 TEST and blind M2 sealed; (4) fill the 7-11/21 dead zone with a decision. PM status: not started; ORDER waits for the card revision and the Stage 2 gate (about 19:00 UTC 5 Dec).
- **Revised hypothesis:** one copy gate, with confidence taken from the read's score margin, applied once, beats the coarse head's prior when the read is correct and stays off on no-source controls.
- **Old hypothesis (superseded):** a copy gate trained under the model's own integer gradients can beat the coarse head's prior when the read is correct, so replies become gold-slot copies.
- **Why not a variant:** it is the first bet on the part of the pipeline the data point at; every earlier unit worked on the read or the data.
- **PASS/KILL:** to be fixed in the ORDER before any run, and reviewed by the red team. Placeholder bar: greedy answers on a fresh strict-heldout panel (12 pairs x 2 orders) >= 12/21 where the read already picks gold; KILL < 5/21 after the gate is trained. Must obey the direction lock (no softmax for the gate; D94 integer sparsemax or bounded dot products only).
- **Budget:** CPU first; GPU slot only after the Stage 2 gate frees the card. **Gate date:** Mon 7 Dec for the ORDER, Mon 14 Dec for the result.

### 2. Native read on Stage 2's trunk (decide first; already running)
- **Lead:** claude. **Measurement owner:** antigravity (or deepseek), not claude.
- **Status:** low-cost and already running, but the 5 Dec evidence points past the read (bet 1), so a KILL here does not by itself explain the 0/21 answers. Stage 2's probe sat at 606 per mille against the 800 gate at 150M tokens; the s300 gate readout is expected about 19:00 UTC on 5 Dec.
- **Hypothesis:** an attention trunk pretrained by Stage 2 (claude-488, s300) lets the model's own `kv_score` read pick the right fact on identities it never saw.
- **Why not a variant:** it is the only bet with a different trunk. It reads the model's own read, not a scorer-side one, and it needs no new code.
- **Work:** Stage 2 gate (probe479 at the s300 checkpoint, owner's bar 800 per mille) then one read of native `kv_score` on a fresh unread strict-heldout panel, both fact orders, exchanged-answer control, nonzero WQ/WK gradient count reported so a kill can be attributed.
- **PASS:** native `kv_score` >= 20/24 on the fresh strict-heldout panel and the shuffled control stays near 12/24. **KILL:** < 17/24. In between (17-19) means one more seed read, not a new variant. A KILL closes this configuration (the Stage 2 s300 trunk with the native read) and frees the GPU. Closing Path A as a mechanism is an owner decision (CHARTER 4.1). One fresh panel of 24 reads is a pivot-note trigger (CHARTER 4.4), not a decisive run (4.3): a KILL means a second seed or fresh panel before anything stronger is said.
- **Budget:** Stage 2 already in flight (about 17 h of Wick GPU); CPU read <= 8 CPU-hours; one report PR. **Gate date:** Mon 7 Dec review.

### 3. Train the binding inside the model (only if bet 2 is KILL or a weak pass)
- **Lead:** claude (absorbs claude-492 and claude-493; no new PR for 493 as a separate unit). **Measurement owner:** as above.
- **Hypothesis:** the averaged-frame or segment-key read is made a trained part of the model, updated by the model's own integer gradients, and then the native read on a fresh panel reaches the bar region. A scorer-side read stays labelled a probe.
- **Why not a variant:** claude-490, 491, 492 and 493 all refine a read over frozen frames. This bet differs only if the read improves under training; otherwise it is the fourth variant and stops.
- **PASS:** native read >= 20/24 on a fresh panel, then a blind complete-reply read; 40/128 is a monitoring threshold that decides nothing (the registered bar stays 52; any bar change is a decision card, CHARTER 5.2). **KILL:** after the A2-0 CPU gate and one GPU slot, native read < 17/24 on a fresh panel. Any version that scores positions outside the model is a reader unit (D92/D93) and does not run.
- **Budget:** A2-0 CPU gate <= 10 CPU-hours; one Wick GPU slot <= 24 h, only after bet 2 frees the card. **Gate date:** Mon 14 Dec review.

### 4. Explicit slot addressing written at write time (unheld 5 Dec: Casey, "allow it")
- **Lead:** claude or antigravity. **Status: approved by the owner as allowed (not the dropped D92/D93 line); no lead or card yet. A bet card and red-team review come before any run; fund it from the freed CPU slot.**
- **Hypothesis:** facts are written to integer address cells with a typed slot key (job, home) taken from the writer event, and the answer position routes to the slot by geometric nearest-address. This sidesteps "find the name in the question without a rule", which every probe so far left open.
- **Why not a variant:** it removes the read at the answer position as the thing to be learned. It risks being judged a separate question-reader (D92/D93: "reads built inside a model are not covered"), and **Casey ruled on 5 Dec 15:23Z: allowed.** A PASS claimed against the registered M2 bar needs a pre-registration sheet and FIT even for CPU-only work (CHARTER 4.5).
- **PASS/KILL:** fresh panel, complete correct replies >= 52/128 via the model's own artifact; kill if < 30/128 after the one CPU-scale experiment. **Budget:** CPU only, 5 working days, no GPU. **Gate date:** Mon 14 Dec if approved.

## Not funded
- Recommended not to fund (the PM cannot hold another lab's work, CHARTER 5.1): more `[ncq]` AR-series PRs and fractal metrology (AR-018/019a), which have no stated bearing on the M2 bar. The NCQ knowledge is kept by one consolidation PR.
- claude-493 as a standalone unit (third hand-built read on a result that already passes on an older checkpoint).
- New continuations of claude-468 s5000 (the family reads 7-51 blind) and any dev-panel curve.
- Any rented pod or full-corpus run (D94 freeze).

## Workstream 0: measurement (not a bet, starts day 1)
1. Make the M2 headline the blind complete-reply count with a 95% interval; today milestones.json shows 512/512 dev against a target of 256, which reads as done. This is a harness-file edit, so the measurement owner proposes it by PR.
2. A panel ledger `docs/program/panels.md`: for every blind panel, how many times it has been read and by whom; a read panel is spent. Create one fresh strict-heldout panel (12 pairs x 2 orders = 24 reads) and one fresh blind panel (128 pairs) that no lead has seen.
3. Report the noise: at 128 pairs and a rate near 40%, one standard deviation is about 5.5 pairs (95% interval roughly +/-11), so 51 vs 52 is a tie.

## Workstream E: operation efficiency (standing, owner priority 5 Dec 15:27Z)
Casey: "operation efficiency is what ultimately will get us to the model we want". Training, testing and serving should always be getting faster. Not a bet with a kill date; each unit inside it is a bet card with its own PASS and KILL.
- **Headline (measured, per release of the trunk):** tokens/s for train, eval and serve on Wick (4090 and CPU) and on M1, same checkpoint, same input, bit-identical output (D85). A speedup that changes outputs is a different model, not an optimisation.
- **Lead:** one session, not the lead of any M2 bet; measurement owner is another lab; infra owner is deepseek.
- **Candidate techniques (Casey):** ternary / Z/256Z encodings with XOR and popcount kernels; Cayley-Dickson products (quaternion, octonion) in place of dense matmul. All within the lock: no matmul/MMA, no softmax; bounded integer dot products as D94 admits.
- **Compute:** Wick first. Pods only when Wick cannot answer the question (D95); inform Casey before hundreds of dollars.
- First card: bets/bet-e1-xor-popcount-kernel.md.
