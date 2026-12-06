# R4 trunk specification (chief architect, 6 Dec 2026)

Written from the repo at main `aa991235` and the units cited. A **proposal with tests**: every criterion below names the measurement it comes from, today's number, the target and the check that fails it. Numbers come from the REPORT cited, which wins over this page. Micro-BPB values are millionths of a bit per byte on DEV-tune (10,807,417 targets) from `claude500-q0`; "order N" is a count table with N tokens of context. Marked **READING** where the sentence is my inference, not a measurement. The plan that executes this is [TRUNK-PLAN.md](TRUNK-PLAN.md).

Asked for by Casey, 6 Dec 02:51Z: "identify exactly how this trunk needs to be build and all of the criteria it needs from our testing to fit exactly into the correct mechanism we need for r4".

## 1. What the tests say, in five lines

| # | Measured | Source |
|---|---|---|
| E1 | A zero-layer model (embedding, norm, head, loss) is 0.031 behind the one-token table at equal tokens (band +0.026 to +0.035). The embedding, 64 x 64 head and square loss lose little at one token of context. | claude-506 U3 |
| E2 | Six layers add part of the second token at 250M and all of it at 735M, and nothing of the third at either: `c0` (250M tokens) is 683 per mille of the way from the one-token to the two-token table, `f0` (735M) 990 per mille, and they are 0.36 / 0.20 behind the three-token table. The third token is worth 0.170 (250M) to 0.192 (735M). **READING, not in the repo:** all six layers hold about 0.8M of 10.86M parameters (the bet 4 lead's arithmetic in the trunk-change draft, outside git). | claude-506 U1 |
| E3 | Every address the model had to **learn** failed; every address that was **given** worked. Learned: WQ/WK gradients zero on 22,528 coordinates and 0/72 loss moves (NCQ S35-S46); Stage 2 attention probe 624 per mille against 800; native read 11-12/24; name-end probes precision under 51%; write gate shut; pair read 69-72% on its own TRAIN. Given: slot keyed 92-98%, value pointed 94.5-97%, 1,110/1,200 with true positions. | #4538, #4525, claude-501 to 504, POSTMORTEM-M2 |
| E4 | A read that enters at the **input** does not become an answer; a read that enters the **head** is out-voted. The exact look-back read (claude-454) lifts fed-answer top-1 from 367 to 451 per mille but answers 0/256 and loses the answer sentence `c0` had (0/20 against 7/20). The hand copy reaches the right coarse cell 20/21 and the right token 0/21 because one 13% gate is applied twice; it also fired on 24/24 no-source controls. | claude-454, claude-494 (#4503) |
| E5 | Reads and tables are cheap; layers and attention are not. Serve is about 74% butterflies and 4.6% KV read (cited from claude-496/ORDER.md:9; the profile notes are not in the repo). Attention roughly halves decode (903 against 1,878 tok/s, claude-485, gap analysis 2). A zero-layer model trains at about 180k tok/s (claude-506 REPORT-U3); six layers at d1024 train at 14 to 15k on a 4090 on the E10 build (bet 3 lead's thread report, 6 Dec; **not yet in the repo**, due in the claude-505 REPORT). The zero-layer model also drops the memory, shift-mix, rotor and ReGLU, so this does not say which part of a layer costs most. | claude-496, claude-485, claude-506 |

Not yet measured, and the spec branches on them: whether quality falls with routed-table size (Q1, claude-505, due about 11:00Z 6 Dec), and whether computed-address context rows capture the third token (claude-508, in build).

## 2. The shape those five lines force

**READING.** The model has one working learning regime: a value stored at an address that is computed, read every step, credited every step. It has no working regime for learning *where* to look. So the trunk is specified as a small geometric core that computes, and addressed memory that remembers, with every address a fixed function of exact token identity or of the state's sign pattern, never a trained selection.

1. **Core (compute).** The V4 layer as built: lifting-Givens butterflies, 8-tap shift-mix, selective S3 rotor carry, bilinear ReGLU, integer RMSNorm. No all-position sparsemax attention layer (E3, E5). Quaternion or Cayley-Dickson blocks may replace butterfly stages only as a measured cost win (gap analysis F1).
2. **Corpus rows (what the training text says).** Trained Q15 rows addressed by the exact code of the last 2, 3 and 4 token ids, added to the residual before layer 1. This is claude-508's arm; it supplies the conjunctions the layers have no room to form (E2).
3. **Session rows (what this conversation said).** The same address function applied to the conversation so far, written at run time with no learned state: the longest ending of 4, 3 or 2 tokens that occurred earlier, and a pointer to what followed it (this part exists: `butterfly_lookback.rs`). Two things are new. (a) The pointed token votes in the **head**, on its own coarse cell and fine slot, through **one** gate applied once (E4). (b) An **anchor register**: the repeats seen inside the current turn (the asked name is one) keep their earlier positions as candidates until the reply ends, so the value can be reached from the first reply token and not only after the reply has repeated the fact's wording.
4. **State rows (what similar contexts did).** The same row read addressed by sign bits of the carried rotor state. It is the only one of the three that can generalise past exact repeats, and the only untested one; claude-508 carries it as a reported-only side arm.
5. **Head and loss.** Unchanged (E1), plus the copy vote of item 3.
6. **Credit.** Rows get the existing input gradient on every read (zero-initialised rows train from step 0). The copy gate gets a local label that exists at every position of every text for free: *the pointed token equals the next token, or it does not*. A rank-margin hinge on that label; no gradient is asked to pass through a selection.

Direction lock: no softmax, no dense MLP, no matrix product. Bounded integer dots appear only where CHARTER 3.3 allows them (ranking at most 32 computed candidates of an in-context read; the hierarchical head). A table addressed by exact token identity was read as project geometry by the coordinator (DECISION-LOG 5 Dec 22:56Z); session rows are a read built inside the one model, which D93's lab reading leaves outside the dropped reader line (it names claude-454's look-back as such a read). Both are readings the owner can reverse.

**Three closed lines that item 3 touches, and why it goes to the owner as a new bet, not a variant.** (i) claude-454 used this same match (`butterfly_lookback.rs:3-5`) and closed with "no variant proposed". (ii) Bet 1 was "one gate drives both levels" and was KILLed at step 0 with "no second variant". (iii) D94 set up the in-context read with "A Gate 0 fail stops the line with no further variation of the test", and Gate 0 and 0b failed. What is different: 454 fed the read at the input and never let it vote; bet 1 never trained its gate and sat on a hand read that found nothing on fresh wording; neither had the anchor register; and the gate here is trained by a label that needs no credit through a selection. That is my argument, and it is the argument of someone proposing a fourth attempt at a told-fact read. So P2 does not start on my say: the census (P1) runs first at no cost, and building P2 is put to the owner as a choice.

## 3. Criteria

Each row: what the trunk must do, why (evidence), today, target, and the check. A change to the trunk is accepted only if it holds every row already met and moves the row it names.

| # | The trunk must | Evidence | Today | Target | Check |
|---|---|---|---|---|---|
| C1 | Keep the one-token path whole | E1 | z0 - order 1 = +0.031 | band upper bound at most +0.05 | zero-layer control rerun whenever head, embedding or loss changes |
| C2 | Use the third token of context | E2 | share of third-token value captured: none (`c0` is 0.192 behind order 2) | beat the two-token table on all three seeds at 250M (2,392,245); share c at least 0.5; then at most the three-token table at 735M (2,177,452) | claude-508 decision rule; ladder unit P4 |
| C3 | Compute every address | E3 | learned addresses: all failed | no trained selection over all positions; trained ranking only inside a computed set of at most 32 candidates, and one trained gate; each new read declares its address function | code review item; a read whose top-k is taken over trained scores of all positions is refused |
| C4 | Credit every row it reads | E3 (zero WQ/WK gradient) | context rows: by construction, unmeasured | at least 99% of rows read in a step receive a non-zero gradient | 200-step throwaway of each new table |
| C5 | Find a repeated name without labels | E3 (name-end precision under 51%; 22-24% of reads off any name-end) | computed repeat match: not measured | asked name's earlier mention is among at most 8 anchors on at least 95% of items, unseen names | claude-509 census (CPU, no model) |
| C6 | Reach the told value from an anchor | E3 (pointer 94.5-97% with positions given) | not measured without labels | value token inside the candidate set (at most 32) on at least 90% of gold reply value tokens | claude-509 census |
| C7 | Stay silent with no source | E4 (fired 24/24), claude-502 (rejection 42-50%) | fails | no anchor on at least 95% of no-source items (repeated common words can fire a match, so this is measured, not assumed) | claude-509 census, then the sealed no-source rows |
| C8 | Let a correct read win the head | E4 (20/21 coarse, 0/21 token) | 0/21 | at least 15/21 token-correct where the candidate set holds gold; then strict panel c at least 17/24 and H2 lower bound 80% | P2 pre-read gate, then the two sealed reads |
| C9 | Not lose the answer sentence (form only: `c0`'s seven carried untold numbers; one 20-reply sample per arm) | E4 (`lb` 0/20, `c0` 7/20) | lost when the read enters at the input | answer-sentence starts no lower than the control without the read | recorded replies through the ordinary client, P2 |
| C10 | Put capacity in rows, with bounded reads per token | E5, gap G5 | 6 context-row reads (claude-508); slope with table size unknown | at most 64 row reads per token; quality falls at least 0.125 per table doubling (Q1's threshold for the product-key table, applied to rows by analogy) | Q1 (claude-505) rule SCALES; reported bytes per token |
| C11 | Train a full pass in two days on one card | E5 | 14 to 15k tok/s at d1024 l6 (E10; thread report, see E5); rows arm unmeasured; batch 256 unvalidated | 2.09B tokens in at most 48 h on one 4090, at least 12k tok/s at the chosen shape; 30k stretch | measured rate in every PROTOCOL; E13 |
| C12 | Serve integer, bit-identical, fast | CHARTER 3.6, 3.7 | 1,498 tok/s Wick one core (#4521); Studio 613.9 steps/s for plain V4 (claude-472); browser unmeasured for any rows model | no drop below 1,000 tok/s native on an M1-class laptop; a measured Studio number; same digest in training, CLI and WASM | serve parity gate; workstream E |
| C13 | Beat counting, which is why a trunk exists | E2, Q0 (R* order-10 1,432,318 on 2.09B tokens) | behind the three-token table by 0.198 at 735M | at equal tokens, below the best count table of any order; novel-target row beside it | ladder unit P4; state rows must add more than the seed spread over exact rows or the layers stay a two-token device |

## 4. What this spec rules out

- More all-position attention trained by next-token credit (Stage 2 gate missed; decode halves).
- Any read whose location is a trained probe of frozen frames (five units, closed 5 Dec 22:51Z).
- Feeding an in-context read only at the input (claude-454).
- Scaling the learned-key product-key memory as the capacity plan before Q1 says it scales; if Q1 reads DOES NOT SCALE, capacity moves to computed-address rows entirely.
- A Cayley-Dickson tower as a quality bet. It touches under 8% of the parameters; it is an efficiency unit.

## 5. Risks, stated now

- **It is count-like.** Corpus rows can at best tie interpolated counting; C13 is the criterion that separates a model from a table, and nothing built so far meets it. State rows are a hypothesis with no positive result.
- **Session rows only copy what was said.** Rephrased relations ("works as" told, "job" asked) need the ranking inside the candidate set to carry meaning; that ranking is trained, small, and has only given-position evidence (E3).
- **Templated data.** Every positive in E3 is on the units' own generators; no held-out support exists. The sealed H2 block and strict panel c are the first.
- **The gate label is local but the reply choice is not.** C9 has one data point per arm.
- **1B-equivalent is not specified here.** The row count, row width and byte format are set by the ladder (P4) and the browser measurement (P6), not by this page.
