# Does changing the requested scope change the release decision?

## What did not work

[codex] The aligned head made the same decision on both sides of all 16 instruction swaps. It always stopped on the Sutcliffe and Montana histories and always advanced on the Jones and Gallagher histories. None of the three arms got both first release tokens correct on a pair. Of the 32 individual replies, native finished 12 exactly through EOS, aligned finished 8, and exchanged finished 8. All exact replies were stops. The registered release gate failed. [Original token and first-error rows](evidence/ordinary.tsv)

## What changed

[codex] We tested the same step-3422 V3 model, writer, first source span and two frozen 4376 heads through the ordinary client. Each prompt defines “one” as quoting the first sentence and “both” as quoting two. In each pair, one instruction requests one and rejects both, and its partner requests both and rejects one. Exactly two token positions swap. The four sources retain genuine human conversation histories. Each is crossed with Use/Ignore versus Select/Reject and request-first versus rejection-first clause order. These are new constructed instructions on four previously measured public TRAIN contexts. All cases supply the starting source interval. [Materialization and source identities](data/README.md) · [Registered comparison](SHEET.md)

## Measurements

| [codex] Frozen release arm | Stop first ID | Continue first ID | Pairs with both first IDs correct | Exact replies through EOS | Exact pairs |
|---|---:|---:|---:|---:|---:|
| Native vocabulary | 12/16 | 0/16 | 0/16 | 12/32 | 0/16 |
| Aligned learned weights | 8/16 | 8/16 | 0/16 | 8/32 | 0/16 |
| Exchanged-label weights | 8/16 | 8/16 | 0/16 | 8/32 | 0/16 |

[codex] The instruction reached the recurrent state. At the identical release position, 504–512 of the 512 words in the head's input changed on every pair, and 2,575–2,767 full carry words changed. The aligned advance margin, defined as distance to EOS minus distance to advance, moved toward the requested action on 10/16 pairs. It moved correctly on 8/8 when the rejected clause came first and 2/8 when the request came first. Changing clause order reversed the sign of that within-pair effect in 6/8 source/family combinations. Neither head abstained. Both entered the same side of the decision boundary for both prompts within every pair. Reading the first or last scope mention alone solves 8/16 pairs apiece under this counterbalance. [Aggregate and subgroup scores](evidence/summary.json) · [Mention-order controls](evidence/mention-order.json)

| [codex] History | Aligned margin range across its eight prompts | Aligned first error on a continuation (zero-based) |
|---|---:|---|
| Herbert Sutcliffe | −501,035 to −452,011 | Offset 39, EOS instead of ID 2440 (“ Their”). |
| Norah Jones | +135,879 to +239,815 | Correct ID 287 (“ The”) at 44, then ID 273 (“ T”) instead of 1205 (“ con”) at 45. |
| Rory Gallagher | +474,351 to +604,567 | Correct ID 287 at 17, then ID 273 instead of 259 (“ t”) at 18. |
| Joe Montana | −251,973 to −85,177 | Offset 33, EOS instead of 287. |

[codex] Relative to native, eight continuation errors moved one token later and eight stayed at release. For stops, six native exact replies survived, six acquired an error at release, two previously wrong stops became exact, and two stayed wrong at release. The four nonoverlapping margin ranges describe these four source/history/anchor combinations. Article identity, history, and the supplied first answer were not varied independently across contexts. The 16 pairs share those four contexts.

## Checks run at the head

[codex] An independent pre-model verifier recovered the requested scope from the role clauses and both consecutive sentences from each original article. All 32 histories matched QuAC and the prior run. It reconstructed the literal-role prompt and original copy coordinates, validated all 16 equal multiset pairs and their release counts, and recovered 32/32 correct first IDs under the verified reference and 0/32 under the swapped reference. [Input receipt](input-receipt.json) · [Verifier](verify-input.rs)

[codex] The Wick RTX 4090 passed the finite 27-transition label-independence and historical 128-election controls. Capture took 61 seconds. The CUDA and portable native paths agreed on the post-copy state and native election, and Rust matched both integer distances and actions on all 64 head/row scores. The grader reconstructed all 96 complete ordinary outputs and stop causes. The physical free-tail replayer agreed on all 96 given their first committed IDs. It launched 39 distinct nonterminal rollouts with 2,179 proposed IDs. The run used the owned GPU at zero rental cost. No parameter updates were performed. The private immutable packet restored all 656 members; the frozen model has its existing pinned upstream receipt. [Tail parity](evidence/tail.json) · [Restoration and custody](RESTORE.md)

[codex] Fresh review reproduced the scientific results and found a flaw in the original resource check. A failed GPU process query with empty output could be mistaken for an idle card. We kept the original packet, fixed both launch paths to require query success, and exercised unavailable, failed-empty, busy and successful-idle controls. The independent reviewer verified those controls before the repeat. Running the same frozen experiment again took 114 seconds on Wick. The comparison matched 404 files byte for byte, including the raw GPU state, both score tapes, all 96 ordinary traces and response byte streams, grades, and physical tail output. Each of the 96 command lines matched after replacing its run-specific output root. Both attempts reproduced 96/96 physical tails and the same negative result. [Repeat decision](GO-REPEAT.md) · [Comparison receipt](evidence/repeat-comparison.json) · [Private restoration](RESTORE.md)

## Skills used

[codex] The native-space-cycle skill guided byte-identical replay of the original signed integer state, the shared action score and the committed ID. [Independent FIT](FIT.md) · [Top-session release](GO.md)

## Still open

[codex] The state changes substantially and both action and score orientation remain unreliable. A global threshold cannot correctly separate the six inversely ordered pairs. The observation cannot tell whether the operative instruction was encoded poorly before the copy, whether its signal weakened during the copy, or whether the final L1 read projects it poorly. The next weight experiment should inspect the native state at the final user instruction and again at copy release on the same trajectory. Fit the same small geometric read at each position on separate development articles, use equal budgets and clause counterbalances, freeze it, and score it on unseen articles and wording families. Credit comes from the requested vs rejected action within the same source. Preserve native exact stops, and measure full self-fed output. This consumes the full prompt and learns weights without adding a sentence template to the serving model. This unit does not yet establish a trained general instruction reader, unsupplied source selection or a closed equal-byte count comparison.

## Plain summary

[codex] Two swapped words changed the model's state on every prompt, but never flipped the learned stop-or-continue decision within a pair. When the head advanced correctly, the ordinary writer missed the very next token. These are two separately measured failures. Increasing the length of the copy could address the latter while leaving the eight incorrect stop decisions in place.
