# Independent Wick readback for address-bound negation

The directed arm's 64 errors were confined to two wording families. In w1, the phrase “repeat sentence two” had no recognized home object, so both members used the frozen vote. That vote sent the stop member to the home row in 32/32 pairs. In w5, the parser missed the indirect “copy the sentence about where I live” request and selected “finish” as the stop anchor, so the continuation member emitted EOS in 32/32 pairs. All 64 errors first diverged at the lookup following the physical third job period. Every arm completed its first pass without a retry, so first and retained scores agree.

| Arm | Exact EOS / 512 | Desired physical flips / 256 | Reversed flips / 256 | Correct positive stops | False positive stops | Correct stops by abstention |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Frozen final clause | 288 | 32 | 0 | 128 | 96 | 64 |
| Unsigned action | 352 | 96 | 0 | 192 | 96 | 0 |
| Clause-wide negation | 384 | 160 | 32 | 192 | 64 | 0 |
| Address-bound negation | 448 | 192 | 0 | 224 | 32 | 0 |
| Disabled carry | 256 | 0 | 0 | 0 | 0 | 256 |

Every desired flip in the four active arms used a written and consumed positive state for both members. An abstention emitted the stop row on 64 continuation requests in the frozen clause arm and all 256 continuation requests with carry disabled.

The directed arm gained 160 exact replies against the final-clause comparator, 96 against unsigned recognition and 64 against clause-wide negation. No exact reply regressed in those three comparisons. The 96 directed gains over unsigned recognition were 32 negated repeat requests and 64 negated stop requests. All 64 w6 unrelated negators were present at their authored positions inside the selected clause. Clause-wide negation reversed both members of all 32 w6 pairs. Directed negation left their recognized affirmative actions intact. The selected clause excluded all 64 preceding-sentence negators in w7, and all 64 w7 replies were exact in every active arm. The directed arm returned 224/256 exact with 96 positive paired flips for each of the two question endings.

| First wrong offset, zero based | 22 | 23 | 25 | 26 | 27 | 28 | 29 | 31 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Expected EOS token 1, emitted token 617 | 2 | 2 | 2 | 2 | 8 | 4 | 8 | 4 |
| Expected token 617, emitted EOS token 1 | 2 | 2 | 2 | 2 | 8 | 4 | 8 | 4 |

The independent replay reproduced all 512 locator ranges and all action and negator receipts in each treatment. All 3,584 passes across the seven effective arms reached the physical target. Each checked lookup examined both 2:0 installed rows and used the actual winner. The fixed correct row reached exact EOS on all 512 rows; the crossed control first failed at the branch in all 512 rows and reversed all 256 pairs. The prior and candidate bytes match on fresh clause, disabled, carry-stop and carry-home replays. The independent and primary grading agreed casewise on each arm's exactness, terminal, first wrong token and offset, the physical form and emitted token, and carried, consumed and applied states.

The full audit on Wick is under `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-negator-action/audit`. The pre-dispatch FIT fixes the inputs and core grader. Disabled readback and grader parity have their own post-run manifests. One preflight invocation failed in the audit query's pair binding before dispatch. Parenthesizing that binding resolved it and a complete rerun passed before the FIT seal.
