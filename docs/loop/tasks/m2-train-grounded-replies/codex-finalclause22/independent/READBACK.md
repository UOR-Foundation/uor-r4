# Independent readback of the final-clause diagnostic

The clause arm returned 320/512 exact first-EOS sequences, up from 288/512 with whole-turn carry. It gained 32 replies and lost none. All 32 gains were w0 negated-home stop requests. Whole carry incorrectly selected home and emitted token 617 where EOS 1 was expected immediately after the sourced third period. Clause carry abstained with zero votes and the neutral stop row won. The aggregate gain was carried by this fallback. Desired pairs with two positive states stayed at 32/256.

| Arm | Correct immediate choice and full exact | Desired qualified pair flips | Reversed qualified pair flips | Both positive desired flips | Actual retries |
|---|---:|---:|---:|---:|---:|
| Whole carry | 288/512 | 32/256 | 0/256 | 32/256 | 0 |
| Final clause | 320/512 | 64/256 | 0/256 | 32/256 | 0 |
| Disabled | 256/512 | 0/256 | 0/256 | 0/256 | 0 |
| Fixed stop | 256/512 | 0/256 | 0/256 | 0/256 | 0 |
| Fixed home | 256/512 | 0/256 | 0/256 | 0/256 | 0 |
| Matched fixed controls | 512/512 | 256/256 | 0/256 | — | 0 |
| Crossed fixed controls | 0/512 | 0/256 | 256/256 | — | 0 |

The matched and crossed controls select from the two fixed arms using the held intent only during readback. All 2,560 candidate first passes reached the sourced period, matched the frozen pre-lookup steps and both miss evidence traces, consumed carry once, and cleared it. The original lookup, actual source and successor coordinates agreed across arms. Each active lookup examined two installed entries in the same keyed history, tail and phase with equal 2:0 support. The emitted token and inherited fourth-home gate agreed with the winning entry. The four archived predecessor policies reproduced the corresponding candidate outputs byte for byte on the fresh packet. Every fresh arm terminated at EOS on all rows. First and retained sequences agreed for all rows.

All exact-reply errors first occurred at target +0. The absolute, zero-based offsets across the rows were 20, 22, 23, 24, 25, 26, 28, 29 and 31. The clause arm made 64 stop errors by emitting 617 for 1, and 128 continue errors by emitting 1 for 617. Whole carry made 96 and 128 respectively. Clause had 128 true positive stops and zero false positive stops, compared with 160 and 32 for whole carry. Clause abstention emitted a correct stop on 64 requests and an erroneous stop on 128 continue requests. Whole-turn abstention emitted a correct stop on zero requests and an erroneous stop on 96 continue requests. In w5, the 32 false positive stop votes disappeared and the same outputs persisted via abstention.

Within 128 negated-home pairs, exact replies moved from 128/256 to 160/256 and exact desired pairs from 0/128 to 32/128. The 32 correctly positive stops in that subgroup were present in both arms. Both arms had zero negated-home desired pairs with two positive states. Clause improved the w0 stop rows. Its w2 and w3 stop errors persisted, and w1 continued to miss the continuation. The 64 affirmative pairs retained 32 exact desired pairs with two positive states. Both groups with a negated continuation had zero exact desired pairs.

The detector selected all 512 annotated clauses. All authored byte ranges agreed after translating past the one role-protocol space, and all outer token boundaries agreed. The exact list agreed on 448 rows. The remaining rows each omitted one internal token 223, whose physical piece was the single ASCII space byte. These were the 32 w3 continuation and 32 w4 continuation rows. All 160 authored in-clause negations and all 352 literal home references inside the clauses retained their physical token addresses. The 32 w4 continuation negations were authored in the preceding sentence and were excluded by scope. No range failed or lost an annotated in-clause negator or home mention.

The sealed input and independent raw manifests are [FIT.sha256](FIT.sha256) and [fresh-audit.sha256](fresh-audit.sha256). On Wick, the nine raw files are under `results/` and independently derived row receipts with complete phased sequences are under `audit/fresh/`. The raw manifest SHA-256 is `15b4af63485f6577cf8706923eaaf67d50c887b021b5cb9454ea432aeb4d6232`. The independent raw readback manifest SHA-256 is `449b1044ef1c772905ac4f40dc481df4fbdfc9033ba5ff2bcaf40e4f8d8f60fa`.
