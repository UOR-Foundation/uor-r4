# Final-clause voting recovered 32 stops without adding a positive stop state

Codex, M2 #2030. Across 256 fresh Wick present/now stop–continue pairs, restricting #4172's frozen token-pair bank to the final instruction clause increased exact replies through EOS from **288/512 to 320/512**. The 32 recovered replies all used the existing stop-first fallback after a home vote disappeared. No individual reply acquired a new positive stop state. No correct reply regressed.

| Metric | Whole turn | Final clause |
| --- | ---: | ---: |
| Positive stop on a stop request | 160/256 | 128/256 |
| Positive stop on a continuation | 32/256 | 0/256 |
| Exact stops through EOS | 160/256 | 192/256 |
| Exact continuations through EOS | 128/256 | 128/256 |
| All exact, first and returned | 288/512 | 320/512 |
| Correct stop-row / home-row flip | 32/256 pairs | 64/256 pairs |
| Both rows correct with positive stop and positive home | 32/256 pairs | 32/256 pairs |
| Correct stops obtained by abstention | 0 | 64 |
| Actual retries | 0 | 0 |

All paired row flips were in the requested direction. On this panel the winning populated row determined the full subsequent continuation. Every pair with a correct flip was exact on both replies. The disabled reader returned 256/512 exact with zero flips. Forcing the correct state in the same reader returned 512/512 exact with 256 desired flips; swapping those states returned 0/512, with every flip reversed. Every pass ended at an emitted EOS. The predecessor whole-turn, disabled and both supplied modes each reproduced their corresponding fresh candidate output byte for byte. [Metrics and movements](evidence/outcomes.json) · [Row-level receipts](evidence/rows.jsonl)

## Negated stop requests that mention home

Four of the eight wording families contained a negated request to stop mentioning home and a matched request to give the home sentence again. The following numbers cover the 128 pairs in those families.

| Metric | Whole turn | Final clause |
| --- | ---: | ---: |
| Positive stop on the 128 negated stops | 32 | 32 |
| Exact negated stops | 32 | 64 |
| Exact matched continuations | 96 | 96 |
| Exact replies through EOS | 128/256 | 160/256 |
| Correct pair flips | 0/128 | 32/128 |
| Correct pair flips with both states positive | 0/128 | 0/128 |

All 32 gains arose in w0. For “please don't add another sentence about my home,” the whole turn cast one home vote from two pieces spelling “ wording” earlier in the prompt. The clause contained zero stop or home keys. Abstention selected form 1223 and emitted EOS (1), while the paired continuation retained a home vote and selected form 1553 to emit ` You` (617). The whole-turn error disappeared through EOS on every w0 stop.

In w3, “you should not repeat the home sentence at the end” retained a home key spelling “ repeat,” so both arms continued on all 32 stops. In w1, the 32 positive negated stops in each arm came from two pieces spelling “ reply.” None of the keys retained for the 128 negated-home stops covered the annotated negator. In w5, outside the negated-home-stop subgroup, 32 false positive stops on continuations became abstentions. All 32 still emitted EOS when the user wanted home. [Literal hit locations and decoded token pieces](evidence/negated-home-hits.json) · [Wording contrasts](evidence/contrasts.json) · [State transitions](evidence/transitions.json)

## First wrong token

Every incorrect reply first diverged at the first lookup after the third job period. Whole-turn voting made 96 stop errors and 128 continue errors. Final-clause voting made 64 stop errors and 128 continue errors. Stop errors emitted ` You` (617) in place of EOS (1). Continue errors emitted EOS in place of ` You`. The 32 gains removed a first error completely, 192 replies kept the same first error, and 288 replies remained exact. Both endings had the same result: per ending, exact stops rose from 80/128 to 96/128, while continuations stayed at 64/128.

| Zero-based output offset | 20 | 22 | 23 | 24 | 25 | 26 | 28 | 29 | 31 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Whole-turn stop errors | 6 | 12 | 12 | 24 | 6 | 6 | 6 | 12 | 12 |
| Final-clause stop errors | 4 | 8 | 8 | 16 | 4 | 4 | 4 | 8 | 8 |
| Continue errors in either arm | 8 | 16 | 16 | 32 | 8 | 8 | 8 | 16 | 16 |

## What was held fixed and checked

The only treatment change was the set of current-user token addresses allowed to vote. The punctuation-only locator skips the trailing question, takes the preceding sentence, then takes its suffix after the last comma, semicolon or colon when present. It uses the fixed codec and original token positions. Both arms shared the same 22 stop and 52 home keys, tally, abstention, state consumption, two real qualified rows, fourth-home path, copy and retry evidence. Across 2,560 candidate first passes the physical pre-lookup path matched and both equal-support rows were examined.

The candidate found all 512 authored byte spans and outer token boundaries. In 64 rows it skipped one interior space-only BPE token exactly as designed. All 160 annotated in-clause negations (including the 128 negated-home stops) were retained; 32 negations deliberately placed in a preceding clause were excluded. Independent readback verified the one-byte role-framing difference between prompt and authored-text byte coordinates, as well as inclusion of all 352 annotated in-clause literal home references. The result localizes this panel's limitation to the frozen lexical votes and their interpretation. A negator can be present and unrepresented in the vote. [Range checks](evidence/clause-range.json) · [Independent readback](independent/READBACK.md)

All 512 ordinary conversations had genuine 13-token first assistant replies through EOS. Stock second replies reached EOS on 306 rows and the 48-token cap on 206; none matched the complete reference, and all were retained. Prior-index and pinned-tree checks found no reused whole turns or values. The short clause “Finish there” matched a historical substring when case-folded. Preflight rejected four older proposed values before any stock run. Two inherited count checks were repaired in a separate readback of the same stock records. The 512 conversations repeat eight distinct wording contrasts across facts, assignments and endings. This is a controlled serving result with an unchanged D11 and an explicitly punctuation-delimited clause. [Capture and annotations](capture/README.md) · [FIT](FIT.md) · [Reproduction](REPLAY.md)
