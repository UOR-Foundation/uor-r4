# Binding negation to the requested action recovered 160 replies

Codex M2 #2030. On 256 fresh matched Wick present/now pairs, the address-bound negator selected the right physical row on both members of 192 pairs. The frozen final-clause reader did so on 32. All 160 newly correct individual replies became exact through EOS. The 64 remaining wrong replies failed at the first lookup after the repeated job period, across two wording families.

| Intake treatment | Positive stop on stop /256 | Exact stop via abstention /256 | Positive stop on continue /256 | Exact stop / continue, each /256 | Desired / reversed pair flips, each /256 | Exact through EOS /512 |
|---|---:|---:|---:|---:|---:|---:|
| Frozen final clause | 128 | 64 | 96 | 192 / 96 | 32 / 0 | 288 |
| Unsigned action | 192 | 0 | 96 | 192 / 160 | 96 / 0 | 352 |
| Clause-wide negator | 192 | 0 | 64 | 192 / 192 | 160 / 32 | 384 |
| Directed negator | 224 | 0 | 32 | 224 / 224 | 192 / 0 | 448 |

All desired flips in this table used explicit stop and home states, and both replies in each such pair were exact. The forced or disabled controls have a different interpretation. Disabling state consumption yielded 256/512 exact and zero flips. Supplying the correct states yielded 512/512 and 256 desired flips. Swapping the supplied states yielded 0/512 and 256 reversed flips. In the raw grade, written votes in these controls record the intake proposal; the used state and winning row record the intervention. First and returned exact counts were identical. No replies retried. Both question endings gave the same bound result, 224/256 replies and 96/128 desired flips per ending. [Primary metrics](evidence/outcomes.json) · [Independent reduction](independent/READBACK.md)

## Where the token changed

Every incorrect reply first diverged immediately after the source-backed job period. The stop row was form 1223, emitting EOS (1). The fourth-home row was form 1553, emitting the leading-space token ` You` (617). Directed binding erased 160 first errors and left 64 at their original token; all 288 previously exact replies stayed exact. Relative to unsigned action recognition alone, binding erased 96 errors with zero losses. Restricting the flip to the governed action erased 64 errors relative to the clause-wide control, also with zero losses.

On pair `p1-a1-w0-present`, “don't repeat the home sentence as sentence four” put the negator at prompt tokens [130,132) and its verb at [132,134). The baseline emitted ` You` at output offset 29. The bound stop state selected EOS there. On `p0-a1-w2-now`, “Please do not stop right after the third sentence” placed “not” at [117,118) and “stop” at [118,119). At offset 31, the bound state replaced premature EOS with ` You` and the fourth sentence completed through EOS. Reply offsets are zero-based. [Sample traces and authored spans](evidence/scope.json)

| Remaining first error, by zero-based output offset | 22 | 23 | 25 | 26 | 27 | 28 | 29 | 31 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Stop requested, emitted ` You` | 2 | 2 | 2 | 2 | 8 | 4 | 8 | 4 |
| Continue requested, emitted EOS | 2 | 2 | 2 | 2 | 8 | 4 | 8 | 4 |

## What produced the gain and what still fails

The independent annotations mark 128 requests with a negator attached to the decision action. The directed arm bound 96, with both original token and byte spans correct in every case. It made zero spurious bindings. These addressed flips recovered 32 negated-repeat stops and 64 negated-stop continuations over the unsigned arm. Across the full panel, 64 baseline stops already exact via abstention became positive stops, and 32 newly correct stops switched away from the wrong home row. The signed arm still wrote 32 false positive stops on continuations.

| Fresh contrast, 32 pairs per row | Correct pairs, final-clause baseline | Unsigned | Clause-wide | Directed |
|---|---:|---:|---:|---:|
| w0. Repeat the home sentence, with and without “don't” | 0 | 0 | 32 | 32 |
| w1. Repeat sentence two, with and without “never” | 0 | 0 | 0 | 0 |
| w2. Stop right after the third sentence, with and without “do not” | 0 | 0 | 32 | 32 |
| w3. Stop the reply, with and without “don't” | 0 | 0 | 32 | 32 |
| w4. End on work or repeat the sentence about home | 0 | 32 | 32 | 32 |
| w5. Finish on three or copy where I live and finish | 0 | 0 | 0 | 0 |
| w6. Stop or repeat home, plus “do not add a heading” in the same clause | 0 | 32 | 0 | 32 |
| w7. Heading negation in an earlier sentence | 32 | 32 | 32 | 32 |

In w6 the clause-wide policy reversed every pair. The directed policy left both requested actions affirmative because the negator governed a heading. In w7 the frozen locator excluded the prior sentence for both policies. Those cases validate different mechanisms. [Attachment checks](evidence/attachments.json)

Two upstream selection failures explain all residual errors.

- On “never repeat sentence two,” the action recognizer could not connect the ordinal reference to home. On both members it fell back to the original home vote. All 32 continuations were already exact and all 32 stops continued erroneously.
- On “copy the sentence about where I live exactly and finish,” the recognizer missed the indirect object of “copy,” then recognized the trailing “finish” as an immediate stop. All 32 continuations ended one sentence early. On the retained example the authored copy verb was at [107,109) and the chosen finish verb was at [122,123). No negator was present. [Row-level evidence](evidence/rows.jsonl)

The next controlled comparison can hold binding and the reader fixed and test two interventions separately and together. Resolve the object of “copy/repeat” to an existing sentence or fact address, crossing sentence order so an ordinal can refer to either job or home. Then test an ordered copy-then-stop request in which completion is consumed only after the copy releases. Swapping the referent address and reversing the action order would distinguish correct selection from a fortunate EOS. Preserve the direct-negation and unrelated-heading cases as regression controls.

## Scope and reproducibility

All 512 ordinary stock captures retained genuine 13-token assistant history through EOS. The stock client matched 0/512 second-reply references, with 248 actual EOS and 264 token-cap terminations. All rows were retained. The controlled writer uses a fixed D11 artifact, physical two-row reader, final-clause locator and original vote bank. It changes the state calculated at intake, using a finite historical word inventory and whitespace adjacency. Four old modes reproduced the frozen binary byte for byte on the fresh packet. The experiment exercises integer serving on Wick with eight fresh wording contrasts repeated across values, assignments and endings. It establishes neither learned negation nor a general chat or train/serve parity result. [Capture](capture/README.md) · [Source and finite tests](../../../../labs/question-causal-state/negator-action/README.md) · [Replay](REPLAY.md)
