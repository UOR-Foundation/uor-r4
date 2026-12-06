# claude-510 report — second and last session-row census [claude]

**Verdict: NOT CLEARED. The name is found and the value is covered on nearly every item, but silence on no-source items misses its bar (141/150, lower bound 88.99%, bar 95%). By this ORDER the census line is closed: no third census, no other K, W, θ grid or anchor source. Whether session rows are built in the model is now the owner's choice, not this unit's.** Headline unchanged: M2 blind 21/128, bar 52/128. Cost $0 (Wick CPU).

## Negatives first
1. **R3 fails.** A3 validation, 150 no-source items: 141 have no anchor at 18 bits (94.00%, Wilson lower bound 88.99%). 148 were needed. Nine no-source questions repeat something from the passage above the threshold. Which tokens is not reported by the tool and was not looked at.
2. **No no-source support on fresh wording.** A3J has none (R3 0/0).
3. **A3J's 200 `a3j-open-N-1` items are a weaker test of R1.** check3 lists them: the asked name is not found in the tool's passage and not exactly once in its question segment. From one row (`a3j-open-0-1`: name at 31, question mark at 44, no sentence end between) the last fact is joined into the question sentence, so the anchor and its target both sit in the question segment. Operator's inference from one row and the counts; R1 hits 199 of the 200.
4. **Second look at one fit set, and the variant was chosen after seeing claude-509's TRAIN grid.** As disclosed in the ORDER. The decision sets were read once, after the review.
5. **Generator text only.** R4 (told-fact slice) was not run in either unit. Every number here is on A3 and A3J wordings.
6. **The existing look-back finds nothing here.** `ConversationLookback` at the read time names the value's position on 0/1,200 items in both sets; all coverage comes from the anchor window.
7. **Review.** PASS WITH FIXES: two of the three new tests could not fail with the feature broken. Fixed before step 3 (36 tests; setting `rows` back to all-source anchors now fails one). `told` refuses a question-only frozen file. `frozen-q.json` records subcommand `fit-theta`; the variant is carried by `anchor_source: question`.

## Numbers (θ = 18 bits, fixed on A3 TRAIN at 4,933/5,000 = 98.66%; K = 4, W = 8; anchors from the question sentence only)
| row | A3 validation (1,200 real, 150 no-source) | A3J (1,200 real, 0 no-source) | bar (Wilson lower bound) |
|---|---|---|---|
| R1 anchor recall | 1,200/1,200, lb 99.68% | 1,199/1,200, lb 99.53% | 95% |
| R2 value coverage | 1,200/1,200, lb 99.68% | 1,199/1,200, lb 99.53% | 90% |
| R3 silence | **141/150, lb 88.99%** | 0/0 | 95% |
| candidate set size | median 9, max 18 | median 9, max 21 | at most 32 |
| another actor's value also in the set | 23 items | 27 items | reported |

Splits: first-written and later actor 600/600 each on validation, 600/600 and 599/600 on A3J; names sharing a final token 316/316 and 13/13. `decide` printed PARTIAL (`evidence/decide.txt`), as the ORDER said it would at best.

Step 1 (TRAIN, reported only): all 298 claude-509 misses are one class, the name's own repeat exists in the question and was crowded out of the four anchors by repeats inside the passage. At θ = 0 the question-only rule finds 5,000/5,000.

## Reading (mine)
Criteria C5 and C6 of the trunk spec are met on these sets by a computed address with no labels: unseen names, both actors, shared final tokens, two wordings. That is the first unlabeled result at the level the given-position reads had (92 to 98%). C7 is not met: a surprisal threshold alone lets 6% of no-source questions through. In the spec the decision to speak belongs to one trained gate, which no census can measure. So what is left is a build decision with a known open risk (silence), and my own rule says I do not make it. It goes to the owner with the count above.
