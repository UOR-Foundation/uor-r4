# The binder recovers the requested opener on both mention orders

**224 of 512 fresh Wick replies still fail through EOS.** With the #4182 inferred pending action fixed, 128 fail immediately after two correct physical sentences on the repeat-or-omit decision. Another 96 reach the terminal home row, emit ` You` (617), then exhaust where ` live` (2097) is required. The largest remaining group shares the `job_action_unrecognized` receipt for the restate/omit wording. The current unit changes the first opening lookup only.

## Controlled comparison

There were 512 ordinary two-turn captures, 256 pairs per comparison axis, and 32 complete requested order × first mention × repeat × terminal blocks. Facts, original source addresses, genuine assistant history, question ending and complete gold stayed fixed within each mention-reversal pair. Historical before/after controls use the reciprocal connector to preserve the requested order. The historical and held-out wording strata each have 256 examples. Both original user declaration addresses are supplied in all four diagnostic arms. Stock D11 served 232 EOS and zero exact second replies at the 48-token cap. [Capture](capture/README.md) · [Non-author FIT](FIT.md)

| Wick diagnostic | Correct first token | Two physically correct sentences | Right next token after those sentences | Exact through EOS, initial and returned | Mention pairs both exact | Opposing requests both exact |
|---|---:|---:|---:|---:|---:|---:|
| Current reader | 384/512 | 384/512 | 288/512 | 240/512 | 120/256 | 32/256 |
| Role-to-sentence binding, with legacy fallback | 512/512 | 512/512 | 384/512 | 288/512 | 144/256 | 64/256 |
| Correct supplied binding | 512/512 | 512/512 | 384/512 | 288/512 | 144/256 | 64/256 |
| Swapped supplied binding | 0/512 | 0/512 | 0/512 | 0/512 | 0/256 | 0/256 |

The constant-job and constant-home arms each ran on all 512 prompts. The evaluator chose between their completed traces for the two supplied controls. Every exact reply also passed physical address checks through every copied period. No arm retried. The fresh predecessor and current-reader runs were byte-identical. The inference receipt for pending action matched on every prompt across the four raw policies. Where the actual opener agreed, the emitted, source, cursor and form trajectories also agreed. Both graders independently reconstructed every initial and returned result and agreed case by case. [Results](evidence/outcomes.json) · [Trace parity](evidence/parity.json)

## Where the first error moved

All 128 current opening errors were home-first requests. In 64 the legacy receipt reported conflicting order relations on the historical before/after family. In 64 it found no order relation in the held-out role-then-assignment family. In both cases the original lookup selected form 1223 and emitted ` Your` (2997) at offset 0. Both phrasings within each twin made the same error. The binding arm instead selected home form 1553 and emitted ` You` (617). All 256 requested-order pairs then switched their opening as requested, up from 128/256. All four arms gave identical replies to the two variants of each of the 256 mention pairs, including the ones they got wrong. [Pairwise transitions](evidence/pairs.json)

| First error after fixing those 128 openings | Rows | First divergent token |
|---|---:|---|
| Entire reply exact through EOS | 48 | None |
| Requested additional job sentence | 32 | At offset 18–20, expected ` Your`. Got EOS on 16 and ` You` on 16. |
| Terminal home continuation | 48 | At offset 19–21 or 28–31, expected ` live` immediately after ` You`. Output ended. |

On the other 384 rows the emitted IDs, source addresses, cursors, selected forms and pending intake matched the current reader, including all 240 previous exact replies. After removing the new receipt, the entire serialized pass matched on 256 rows. On 128 more, the new reader explicitly selected the same job opener that the legacy reader reached with a null inferred role. The net gain was 48 rows or 24 complete mention pairs. The 256 fresh-wording rows improved from 120 to 144 exact and the 256 historical-family rows also improved from 120 to 144. Reordering mentions alone revealed no first-mention shortcut in this panel. The controlled failure tracked whether the reader recognized the requested role assignment. [Movements](evidence/movement.json) · [Remaining errors](evidence/residual.json)

For example, “The residence is assigned to sentence one, while the workplace is assigned to sentence two” and its twin “The workplace is assigned to sentence two, while the residence is assigned to sentence one” both require home, job, then an additional job sentence in this case. The original reader emitted ` Your` immediately in both. Binding and the correct control copied home and job from their physical spans, then emitted EOS (1) at offset 19 where the repeated job should begin with ` Your`. The swapped control retained the offset-zero error in both. [Example pair and full emitted IDs](evidence/example-pairs.json)

## What the binding result establishes

The candidate produced two explicit role-to-ordinal assignments on **384/512** prompts. It abstained with `incomplete_slots` and used legacy recognition on all 128 location-then-instruction prompts. The fallback was already correct on every one. The 512/512 correct first tokens therefore describe the combined policy. The recognizer is a bounded prompt-span grammar, with the existing native D11 integer lookup and copy path. These runs did not evaluate training, open-ended chat, an unsupplied fact-address reader or device speed. [Binding and fallback counts](evidence/binding.json) · [Implementation](../../../../labs/question-causal-state/role-slot/README.md)

The next discriminating test is to keep this opening policy and exact writer fixed and vary the repeat/omit wording around “Restate my work detail” and “Omit the additional statement”. Compare native pending recognition against correct and swapped pending bits at the verified second period. On these fresh traces, all 128 wrong immediate branches had an unrecognized job action. Separately, the 96 missing successors after the terminal ` You` all followed home-first requests. They warrant a successor-read control at that specific opening. Neither change was made in this comparison.
