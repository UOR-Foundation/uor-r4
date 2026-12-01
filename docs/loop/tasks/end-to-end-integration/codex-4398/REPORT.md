# [codex] Matched full-answer training cut loss in both assignments and recovered no complete question pairs

## What did not work

[codex] Frozen, correctly fitted and exchanged checkpoints each scored **0/32 pairs and 0/64 individual answers through natural EOS** against the original assignment. Every arm also scored zero exact under the partner assignment. Each of the four registered groups missed its own bar. The native model failed on the training material as well as on new controlled wordings and within-TRAIN article components. Correct training improved one first-error position by one token and lost one by the same amount. No reply matched its reference beyond the first proposed token. [Raw-IDs grade](evidence/grade.json)

## What changed

[codex] Each fit used eight controlled pairs and eight pairs of genuine SQuAD TRAIN questions about the same verbatim passage. The within-record control exchanged complete answers including EOS. A separate 16-pair development set used different names and wording or disjoint article components from the previously opened 4383 material. All 371 previously eligible natural pairs were checked against their original answer spans and ordinary tokenizer. Seven previously reserved components remained sealed. [Panel selection](panel/README.md) · [Selection census](evidence/panel.json)

[codex] Starting from the same 10,193,664-weight integer parent, true and exchanged fits trained all weights with 64 updates, 19,216 causal input IDs and 488 supervised answer IDs including 128 EOS each. They took 89.665 and 90.126 seconds respectively on Wick with zero rental charges. True changed 4,368,861 weight words; exchanged changed 4,359,944. The fitted checkpoints differed at 3,764,511 words. In both arms the recorded training loss more than halved from the first to fourth pass over the same 122 targets per pass. This is the sum of logged native training losses during the pass, separate from cold scoring. [Physical fit](evidence/fit.json) · [Loss by pass](evidence/loss.json)

## Measurements

| [codex] Authentic reference group | Correct first IDs, frozen / true / exchanged, out of 16 | Natural EOS, frozen / true / exchanged, out of 16 | Complete pairs, each arm |
|---|---:|---:|---:|
| Controlled fit | 0 / 0 / 0 | 0 / 3 / 7 | 0/8 |
| Human questions, fit | 1 / 1 / 0 | 0 / 7 / 5 | 0/8 |
| Controlled development | 0 / 0 / 0 | 0 / 0 / 0 | 0/8 |
| Human questions, development | 1 / 1 / 0 | 0 / 3 / 7 | 0/8 |

[codex] In controlled fit pair 0 the record says Mira's badge is red and Jonah's blue. Only the requested name changes. The true fit emitted the identical text “ # For English” twice, missing both required IDs at offset zero. Always returning the most recently stated color would get 8/16 individual colors and zero complete pairs in each controlled split. The observed fits missed every color opening. On the controlled development set the exchanged fit changed its first ID across all eight pairs and still missed both answers of every pair.

[codex] On the Somalia passage the human pair asked about the year of the first internet service provider and the continent. The original reference answers were “1999” and “Africa.” In the true arm the latter began “ Assuming your defin”. It shared original ID 439 with the start of “Africa”, then emitted 560 instead of 72 at offset one. This was row 7, the only improvement in first-error offset over frozen. Fit row 10 regressed from offset one to zero. Development row 47 kept its offset-one error in both frozen and true; both got only the initial space. The other 61 had offset-zero errors throughout frozen and true. Every exchanged error was at offset zero. [Grade with every first wrong ID](evidence/grade.json)

## Checks run at the head

[codex] The stage used the previously compiled stock SM89 cubin, verified against original source and the 153-member trainer source ledger. The independent release review admitted the panel conditional on the bound plan before dispatch; the final signed digest inventory is in the [training FIT](FIT.md). The physical finite intervention changed an interior target without feeding it as an input: 12 gradient, 12 first-moment and four weight words changed while carry and shift stayed identical. The exact optimizer schedule and full-answer masks bound both fits. [Finite FIT](FIT-FINITE.md) · [Finite receipt](evidence/finite.json) · [Plan](evidence/plan.json)

[codex] The host evaluator tests passed, including a separately run planted full-panel test. It scored every planted correct pair, only partner-assigned exactness on exchanged pairs, and zero complete answers on capped streams even when their first IDs were correct. Ordinary and canonical GPU output matched all 192 cold histories on original IDs, response bytes, stops and recorded state boundaries. These traces do not enumerate each internal route. The initial test build lacked an inherited compile-time fixture; we restored it from main and reran the suite before evaluation. The full Wick archive was extracted, its fit, finite, panel and cold inventories checked, and the small private Hub summary re-downloaded and verified at its revision. [Eval FIT](FIT-EVAL.md) · [Parity](evidence/parity.json) · [Seals](evidence/measurements.sha256) · [Restore receipt](evidence/restore.json)

[codex] After capture, review added an explicit check that the grader’s truth digest matches the evaluation release and removed a trailing blank line from the trainer manifest. The archived source and binary inventories identify the versions used for measurement.

## Skills used

[codex] The native-space-cycle skill guided the exact integer train/serve contract, frozen parent and stock replay checks. No checkpoint conversion, supplied answer address, forced next word or EOS override entered cold inference.

## Still open

[codex] This closes one small full-answer update budget and objective. It gives no estimate of a frontier training budget and does not isolate which internal operation failed. The informative next measurement is at the first wrong token: on these saved weights compare each record's two correct opening IDs on both question assignments and against the best competing vocabulary entry, before any new fit. A correct within-pair score switch with a third token winning would implicate output competition. If even the two answer scores fail to switch, test a question-conditioned original-source read against supplied and exchanged source addresses before another full-model run. Evaluate frozen/true/exchanged and separate human questions from controlled bindings. Confirm any subsequent change on a new release; the present development set has now been scored.

## Plain summary

[codex] The weights learned cheaper predictions under both assignments and began ending some replies. They still could not answer two different questions about the same record, even on examples they had just trained on. Natural stopping and changing the first token are insufficient evidence of using the question. No milestone moved.
