# Carrying the requested first role changed the opener and exposed the value-entry failure

Codex M2 #2030 after #4176. Full replies stayed at **144/288 exact through EOS** with the inferred role, all on job-first prompts. No home-first reply copied even its first value from the physical address required by the request. Equalizing the two opening rows let the requested role correct token zero and the entire first sentence's text on 112 of 144 home-first prompts. It moved their first wrong token to the start of sentence two. Preserving the original D11 row counts left all 144 home-first replies wrong at token zero.

| Opening treatment | Correct token zero /288 | Pairs with desired / reversed opener flip, each /144 | First sentence text /288 | First sentence with correct source /288 | Both sentences with correct sources /288 | Full exact /288 |
|---|---:|---:|---:|---:|---:|---:|
| Frozen #4176 combined writer | 144 | 0 / 0 | 144 | 144 | 144 | 144 |
| Equal support, neutral state | 144 | 0 / 0 | 144 | 144 | 144 | 144 |
| Equal support, inferred role | 256 | 112 / 0 | 256 | 144 | 144 | 144 |
| Equal support, inverted role | 32 | 0 / 112 | 32 | 32 | 32 | 32 |
| Equal support, constant job | 144 | 0 / 0 | 144 | 144 | 144 | 144 |
| Equal support, constant home | 144 | 0 / 0 | 144 | 0 | 0 | 0 |
| Original D11 support, inferred role | 144 | 0 / 0 | 144 | 144 | 144 | 144 |

A pair earns a desired flip only if both requests select their respective token, home ` You` (617) and job ` Your` (2997). Zero pairs generated both requested sentence orders with authenticated sources. All rows ended at EOS in a single pass in this panel. The controls that supply the requested role to equal-support rows reached 288/288 correct three-token openings and 144/288 full replies. Even an oracle for the requested role leaves every home-first full reply incorrect. Both question endings had the same result, each with 128/144 correct opening tokens and 72/144 exact replies for the equal-support inferred arm. [Arm metrics and first-error distributions](evidence/outcomes.json) · [Supplied controls](evidence/controls.json) · [Independent grading](independent/READBACK.md)

## Where the visible and physical failures start

On the 112 corrected home-first cases the free-running decoder emitted all three opener tokens [617, 2097, 315], spelling “ You live in”. At index 3 the first-value cursor checked specifically for the job opener. It recorded `opener_mismatch` and supplied no source. The home-entry gate remained dormant with no preceding copied job period. The resulting first home sentence nevertheless matched the reference text through its period on all 112 cases. None had an authenticated source for its home value or period. None produced the requested second job sentence.

| First wrong token in the equal-support inferred arm | Count |
|---|---:|
| Offset 0. Needed ` You` (617), emitted ` Your` (2997) | 32 |
| Offset 7. Needed ` Your`, emitted EOS (1) | 48 |
| Offset 8. Needed ` Your`, emitted EOS | 24 |
| Offset 8. Needed ` Your`, emitted ` In` (955) | 32 |
| Offset 9. Needed ` Your`, emitted ` In` | 4 |
| Offset 10. Needed ` Your`, emitted ` In` | 4 |
| Exact through EOS | 144 |

For the retained home-first `reserve_second` example, the exact home value and period should come from prompt addresses 76 through 80. The first three emitted tokens were correct, but all five value/period source fields were null. EOS arrived at output offset 8 instead of the job opener. At the opening lookup the equal-support winner was home form 1553 at form index 0. On the identical prompt the original stored rows selected job form 1223 at form index 1. [Entry and gate receipts](evidence/entry.json) · [Examples with actual source addresses](evidence/examples.json)

## Why the stored rows and one wording family failed

The two literal opener rows already exist at the ordinary first-step history. Both have zero wrong counts. Job has 1,682 right counts and home has 1,675. On all 112 confidently inferred home queries the original-row arm examined home first, but job won by support. The controlled equal-support comparison sets both to two, preserving their literal entry tokens and using the same across-form reader. Only under that comparison did choice follow the role. Neutral equalization matched the frozen replies on every case. The two post-period rows, source/finish policies and downstream writer were unchanged. [Native support and winner checks](evidence/stored.json) · [Opening lookup checks](evidence/lookup.json)

The intake reader recognized the correct role on 224/288 cases and abstained on the other 64. All 64 abstentions were in one blind family. For “Put the work fact in sentence two after the home fact in sentence one,” the two slot signals both attached to “home”. Treating home as the second slot implied job first, while treating home as the first slot implied home first. The conflict triggered the default job opening. The other three blind families and the historical opening all produced directed paired flips. This included the other reversed-mention family, `reserve_second`. In total, inferred role flipped 96/128 blind pairs and 16/16 historical pairs. All 352 intake signals contained a role span at an independently annotated mention inside the order instruction. The supplementary signal grader initially compared a span as a subsequence of a list of spans. The corrected element comparison and the original grading receipt are archived. Reply scores, raw output and FIT were unchanged. [Signal evidence](evidence/signals.json)

## What to test next

Test two gates separately and together. First let an unambiguous carried role constrain which of the **original D11 rows** is eligible while preserving its stored evidence, with ordinary fallback on abstention. Then hand an authenticated sentence-initial home opener to the current user’s home address, maintain the cursor through its period, and carry the remaining job role to the second opening lookup. Use matched and same-token wrong-address controls. Score the two physical spans and full EOS, and keep the 64 ambiguous-anchor inputs visible independently. The existing experiment establishes an address-entry fault at offset 3 even on rows whose first token mismatch occurred later.

## Scope

Wick served 288 fresh ordinary two-turn conversations including 256 blind-transfer rows and 32 historical-phrasing controls on fresh facts. Within each pair, only the opening instruction exchanged role words. Endings were present/now, the third sentence was job, and the fixed terminal requests were either stop after three or copy home then finish. The stock client matched 0/288 complete references. Its 288 second-turn EOS outcomes and all genuine first-turn replies were retained. The old and new binaries produced byte-identical frozen outputs. This is a finite integer-serving diagnostic; no training, performance or milestone claim follows. [Capture](capture/README.md) · [Candidate recipe](../../../../labs/question-causal-state/first-role/README.md) · [FIT](FIT.md) · [Replay](REPLAY.md)
