# Does changing the instruction flip the post-period row?

On **96 of 128** fresh Wick stop/continue pairs, the enabled carry selected home for both members. On the other **32 pairs**, changing only the wording flipped the actual winning row in the requested direction, from form 1223 / EOS to form 1553 / ` You`. Those 32 pairs all came from one of the four held wording families. Every correct stop used the stop-first fallback after a zero-evidence abstention. The selector produced 224 home states, 32 abstentions and **zero positive stop states**.

| Policy at the third job period | Correct next token | Correct row flips / pairs | First exact through EOS | Returned exact through EOS | Retried |
| --- | ---: | ---: | ---: | ---: | ---: |
| Frozen #4170 native path | 128/256 | 0/128 | 16/256 | 16/256 | 0 |
| Both rows, carry disabled | 128/256 | 0/128 | 128/256 | 128/256 | 0 |
| Both rows, wording-derived carry | 160/256 | 32/128 | 160/256 | 160/256 | 0 |
| Both rows, derived state inverted | 128/256 | 0/128 | 128/256 | 128/256 | 0 |
| Both rows, correct state forced | 256/256 | 128/128 | 256/256 | 256/256 | 0 |
| Both rows, swapped state forced | 0/256 | 0/128 in the requested direction | 0/256 | 0/256 | 0 |

All 128 forced-swapped pairs physically flipped in the opposite direction. Disabled and inverted both selected stop on every prompt. Inverting an inferred home gave stop, while inverting abstention left the stop-first fallback intact. The older constant-state controls independently scored 256/256 correct and 0/256 crossed and reproduced their #4170 raw output byte for byte. All equal-bank passes actually visited and qualified both physical rows before emission. The two candidate rows had the same stored support and both were present at the same history/tail. The inherited direct copy, both retry evidence checks and prefix through the released job period remained fixed. [All rows](evidence/rows.jsonl) · [Aggregate and paired outcomes](evidence/outcomes.json)

## What flipped and why

At intake the candidate scans only the actual current user's content. It packs adjacent 12-bit token IDs using the existing integer ladder address and counts each distinct matching key once per state. The frozen labelled dictionary comes from the four stop/continue contrasts in #4170, with shared and historical background keys removed. It contains 22 stop and 52 home keys. A strictly greater count writes the corresponding state. Equal scores cause abstention. The stored state is consumed once at the physical period and orders the same two equally supported rows; both are examined by the reader. Home-first selects the populated home opener, which satisfies the existing fourth-home gate. This is a supervised lexical memory attached to a fixed D11 serving path. No fresh span, label, or reference enters the writer. [Writer and bank recipe](../../../../labs/question-causal-state/instruction-carry/README.md) · [Independent FIT](FIT.md)

The numbers below are the actual distinct stop/home key counts on each individual row in each family. Each family contained 32 pairs across endings, value assignments and facts.

| Family | Stop instruction score | Continue instruction score | Actual stop / continue winners | Exact pairs |
| --- | ---: | ---: | --- | ---: |
| w0, a fourth sentence would be redundant / echo sentence two | 1 / 3 | 1 / 3 | home / home | 0/32 |
| w1, do not continue / do not finish there | 0 / 1 | 0 / 1 | home / home | 0/32 |
| w2, do not include the home sentence again / include it again | 0 / 7 | 0 / 7 | home / home | 0/32 |
| w3, that is the end / that is not the end, repeat home | 0 / 0 | 0 / 2 | stop via abstention / home | 32/32 |

In w3 the two home hits on the continuation were inside the changed instruction. The stop side had no hits anywhere. In w1 all hits came from unchanged text. Across the whole panel, 224 physical matching occurrences lay inside the changed token span and 704 outside, with none straddling its boundary. Voting counts distinct keys, so those occurrence counts do not directly give scores. Half the pairs made the continuation instruction shorter and half made it longer. All 32 successful flips were in the latter group. The architecture reads the whole current user turn and does not explicitly test length, pair labels, or negation. Four wording contrasts bound the generalization claim. [Address attribution](evidence/attribution-summary.json) · [Complete wordings](capture/wordings.rs)

## First wrong token and retained replies

Every enabled continuation was exact through EOS, **128/128**. Enabled stops were **32/128** exact. The other 96 first and returned replies first diverged immediately after the third job period: they emitted ` You` (617, the home row) where EOS (1) was required. All 96 ultimately reached EOS after the unwanted home sentence.

| Zero-based output offset | 20 | 22 | 23 | 24 | 25 | 26 | 27 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| First errors, enabled carry | 6 | 24 | 24 | 12 | 12 | 6 | 12 |

Both `present` and `now` returned 64/64 exact continuations and 16/64 exact stops. Compared on identical rows with the disabled carry, enabling it recovered 128 continuations, regressed 96 stops and preserved 32 exact stops. Compared with frozen native, it recovered 150, regressed six and kept ten exact; 90 rows retained their first mismatch. On the fresh native reference 128 reached EOS and 128 capped. In all five equal-bank policies 256/256 reached EOS, including wrong completions. The forced correct and swapped states isolate the effect of which row wins in this same reader. [Matched first-error movement](evidence/outcomes.json) · [Independent readback](independent/READBACK.md)

## Scope

Wick captured 256 new ordinary conversations with genuine assistant history; every original first turn reached EOS. The unaided second reply reached EOS on 166 rows and the 48-token cap on 90, with 0/256 exact through EOS. All references fit in 21–37 tokens. Every planned row was retained. The frozen feature bank was independently rebuilt from historical spans without access to the held answers. The current test qualifies the controlled instruction-to-row handoff on this panel. The open problem is recognizing a positive stop instruction when its text or the shared context mentions a home continuation. [Capture](capture/README.md) · [Reproduction and archive](REPLAY.md)
