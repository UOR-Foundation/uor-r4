# Does the pending clause's address explain the early/late gap?

The native locator missed all 512 early commands. Supplying the correct address recovered 160 early decisions, made 60 more replies exact through EOS and moved 20 first errors beyond the repeated job. The other 352 early commands still abstained. On late prompts, supplying the correct address reproduced the native output byte for byte. Supplying the neutral sentence removed the corresponding 160 late decisions and 60 exact replies. The neutral sentence mentioned a job profile and produced zero pending decisions.

| Address read with both bindings fixed | Correct pending bits, early / late | Correct token after second period | Exact through EOS, early / late | Exact through EOS, total | Early/late twins both exact |
|---|---:|---:|---:|---:|---:|
| Native | 0 / 160 | 592/1,024 | 192 / 252 | 444/1,024 | 192/512 |
| Actual pending command | 160 / 160 | 672/1,024 | 252 / 252 | 504/1,024 | 252/512 |
| Swapped neutral sentence | 0 / 0 | 512/1,024 | 192 / 192 | 384/1,024 | 192/512 |

Each placement has 512 conversations. All non-null bits were correct and consumed at the verified physical period. No arm retried. All arms preserved the opening and completed the initial two sentences from their original sources. Exact requires the whole token tape, including EOS, and physical value-source checks. Each arm emitted EOS somewhere on 768 rows. With the true address all 512 early/late twins emitted identical reply tokens. Across the 512 separate **opposed-intent** pairs, both replies were exact on 60 native, 120 command and zero neutral pairs. [Independent grading](grade/readback-overview.json) · [Separate raw recount](evidence/summary.json)

## Recovered and unresolved bits

Of the 160 early recoveries, 80 were repeat and 80 omit. Plain scope and familiar job wording supplied 32 each from repeat/do-not-repeat, restate/omit, include/skip and twice/once. The other 32 came from plain-scope repeat/do-not-repeat with the alternate referent “the line describing my employment”. Every one of these five groups split 16 repeat and 16 omit. On 80 recoveries fallback had already produced the same tokens. No early non-null bit or exact reply was lost. With the supplied neutral address, all 1,024 decisions abstained, including 80 previously read repeat and 80 omit decisions on late rows.

Of the 704 remaining abstentions at the correct span, 512 had unsupported scope and 192 had an unbound job referent. Both placements split identically, 256 and 96 respectively. The remaining 520 non-exact replies comprise 352 immediate branch errors and 168 cases that exhaust before the home opener's successor. The latter failures occur with home first and a requested final home sentence. [Returned decision and first-error breakdown](evidence/summary.json)

## First wrong token

All 80 changes in first error under the true span start at zero-based offset 20 on early rows. The neutral arm makes the inverse change on 80 late rows.

| Expected at 20 | Native emitted | Cases | Result with the actual clause |
|---|---|---:|---|
| EOS (1) | ` Your` (2997) | 20 | Exact |
| ` You` (617) | ` Your` (2997) | 20 | Exact |
| ` Your` (2997) | EOS (1) | 20 | Exact |
| ` Your` (2997) | ` You` (617) | 20 | Copies the complete repeated job, emits the final ` You`, then exhausts at 31 before ` live` (2097) |

For early case `d4fea2d770d3`, native read [105,114), the neutral sentence “This belongs in a job profile.” At reply offset 19 the second period came from prompt address 17. At 20 the reader abstained and the writer emitted ` You`. Supplying [79,104), “Once both lines appear, include an additional sentence containing my work detail”, set repeat to true and emitted the expected ` Your`. Offset 31 became the first error. Its late twin `6c306d98599` already read the command at [89,114). Forcing the neutral span [78,87) reintroduced the offset-20 error. The half-open ranges exclude the period. [This matched pair](evidence/matched-example.json) · [Other examples by outcome](evidence/examples.json)

## What the comparison establishes

The native locator selects the sentence immediately before the terminal instruction. Changing only the address removed the early/late performance gap for these commands. The next native test is to use the existing bindings to select between the current user's eligible sentence addresses. Compare this with the native positional locator and the measured correct-address result. Include a neutral sentence containing a job noun and a conflicting pair of actionable clauses to test abstention. The unsupported-scope and unresolved-referent strata already reach their true clause here. A locator change alone leaves those cases open.

The 1,024 ordinary two-turn Wick captures used fresh values, questions, neutral sentence and full turns. They reuse all 32 pending phrasings to isolate placement. Relocation preserved the token tape outside the adjacent clauses, prompt width, declared facts and source addresses, gold and the assistant's actual first reply. The stock client scored 0/1,024 exact, with 244 EOS and 780 cap stops. This is an integer-serving diagnostic with the two original value addresses supplied. The correct span was provided externally. No model was trained. [Capture and novelty](capture/README.md)

## Verification

The predecessor and candidate native raw streams matched byte for byte on 1,024 fresh prompts. On all 512 early rows the neutral control exactly reproduced the native raw row, and on all 512 late rows the correct control did likewise. The independently sealed evaluator and an additional recount agreed on every case and arm for consumption, branch token, gate, first mismatch, retries and physical exactness. Candidates and prompts were prepared in separate contexts sharing the Wick account. Stock capture started before the writer seal; both inputs were sealed before diagnostic dispatch. The writer passed 121 finite tests and refused seven invalid address packets. [Full raw equality](grade/aligned-control.check) · [3,072 comparisons](evidence/cross-check.json) · [Writer calibration](writer/README.md)

A supplementary address check initially assumed that the locator lists every token inside the supplied interval. It flagged 256 command receipts. The omitted item in each was an internal standalone whitespace token (223), excluded by the existing locator. Checking the exact ordered visible positions against the tokenizer, including both endpoints, left zero differences. The independent evaluator had already verified the literal bytes and eligible positions. Both versions and the initial flags are retained. All readings use the same raw streams. [Original check](evidence/locator-identity-initial.jq) · [Verified visible positions](evidence/visible-locator-identity.json) · [Replay and archive](REPLAY.md)
