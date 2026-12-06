# Program status (updated 6 Dec 2026 17:15Z)

M2 headline: blind 21/128 against a bar of 52. The working line is the trunk: [TRUNK-SPEC.md](TRUNK-SPEC.md) says what it must be and [TRUNK-PLAN.md](TRUNK-PLAN.md) orders the units. Numbers below come from the PRs named, which win over this page.

**6 Dec 2026 18:25Z, owner:** the lab runs on the goal lock and the five-rung ladder in [OPERATING-MODEL.md](OPERATING-MODEL.md). Lowest unpassed rung: **1** (synthetic mechanism tests). No unit runs above it; rows below that sit on rungs 2 to 5 are paused or finishing with no follow-up, as listed in section 7 of that page.

## Closed (configurations only; closing a mechanism is the owner's, CHARTER 4.1)
| Line | Result | Where |
|---|---|---|
| Bet 1, output head and copy gate | Step 0 KILL | #4524 |
| Bet 2, native read on the Stage 2 trunk | probe479 624 per mille at s300 against 800 | #4538 |
| Bet 3, trained binding on the frozen state | 16/24 on the fresh strict panel, under the 17 KILL line | #4525 |
| Bet 4, slot addressing on the frozen snapshot | five units, none localises the name without labels; closed 5 Dec 22:51Z | #4520 #4541 #4546 #4549 #4550 |
| P2, session rows (computed address for told facts) | claude-511 stopped before training; claude-512 stopped at its coverage gate (first value token in the candidate set on 34% of told replies, bar 85%); claude-513 value-side census FAIL (best 85.7%, with the set overflowing on 46%). No model trained, $0 | #4579 |
| Q0, V4 against count references | `f0` 2.376, 1.66 x the order-10 reference; ties its own two-token table at equal tokens | #4551, #4556 |

## Running now
| Unit | Lead | State | Next gate |
|---|---|---|---|
| P0 corpus context rows (claude-508) | trunk-rows thread | ORDER red-teamed, crate build under way (#4565 draft) | three seeds at 250M: below the two-token table 2,392,245; share of the third token reported |
| Q1 table-size scaling (claude-505) | bet 3 lead | nine models scored: DOES NOT SCALE, -0.0027 BPB per table doubling (line -0.063); REPORT with the under-training check pending (#4560) | product-key memory stays at `sk16`; capacity goes into rows |
| P1 session-row census (claude-509, claude-510) | chief architect | done, NOT CLEARED; P2 then closed (see Closed) | decided P2 |
| Workstream E, training speed | efficiency lead | E10 merged (1.82x, bit-identical); batch 256 gives 3.19x, quality unvalidated (#4559) | held-out validation of batch 256 (E13) |

## Stopped
Read probes and hand reads on the frozen checkpoint; variants of bets 1 to 3; further Stage 2 snapshots; all-position attention trained by next-token credit.

## Open for the owner
None blocking. D95 and D96 numbers await the maintainer's entry in docs/integration/DECISIONS.md.

- 6 Dec, P1 census (claude-509, claude-510): NOT CLEARED. Name found and value covered on 99.9% or more of A3 validation and A3J items with no labels; silence on no-source items 141/150 (lower bound 88.99%, bar 95%). Census line closed; building session rows in the model is an owner choice.
- 6 Dec, P2 (claude-511, 512, 513): closed as an M2 lever at $0. Both computed addresses for told facts fail on the conversational TRAIN dialogs: the question and the fact share no rare token in first-person wordings, and invented values tokenize into pieces no rarer than the words around them. C3 (compute every address) holds for corpus rows and does not extend to told facts in a session. The next M2 unit is a trained in-context read (chief architect, after P3), carrying a no-source dialog kind and the claude-511 local gate label, keys trained with no softmax, trunk frozen.
- 6 Dec, claude-514 (ceiling probe of a sentence-pooled trained read on frozen frames): KILL by its recorded rule at $0. 90.6% on held-out question wordings, but the swapped-question control stays 31 points above chance (allowance 5). The existing trained read of claude-468 already wins the same elections at 91 to 92%, so the M2 blind gap is transfer, not election on seen wordings. No claude-515. The M2 read line is paused and waits on trunk quality (P0, P4, the claude-508 arms); this is sequencing by the program, not an owner ruling. The transfer question (does the read hold on unseen wordings) is first in line once a context-row trunk is frozen.
- 6 Dec, P0 context rows (claude-508, PR #4565): CLOSED at this size and budget. 2,413,053 to 2,414,484 micro-BPB on three seeds against the two-token count table's 2,392,245 (+0.021, bands above zero); 0.143 better than `sk16`. P4 is not earned. Next: a $0 collided/uncollided split, then the zero-layer-with-rows run the plan recorded for this outcome ([TRUNK-PLAN.md](TRUNK-PLAN.md) "P0 result"). Q1 (claude-505) interim points to DOES NOT SCALE.
- 6 Dec, claude-520 (split of the P0 tapes by row ownership, $0, #4604): where a three-token window holds both rows the arm ties the three-token table; where it owns 90% or more it is 0.114 to 0.119 better on all seeds. Row capacity is not the limit; the miss is in rare, crowded windows. Next is claude-521 (#4606): zero-layer model at two table sizes, about $5.
- 6 Dec, claude-521 (zero-layer model at two row-table sizes, one seed, #4606): with 2^22 rows per length and no layers the model reads 2,298,257, **0.094 below the two-token count table**, the first of the line to beat it; still 0.076 behind the three-token table. At 2^18 rows the six layers add nothing net (-1,010 micro-BPB). Trains at 473k tok/s, decodes at 36k tok/s on one core. Next: one six-layer run at 2^22, and a token ladder of the zero-layer rows model to 2.09B tokens ([TRUNK-PLAN.md](TRUNK-PLAN.md)).
