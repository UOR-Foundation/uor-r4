# Learning when to stop after an authenticated source span

## What did not work

[codex] The learned release action failed the registered transfer and stop-preservation gates. On 12 reserved pairs, the aligned head got both first release IDs right on one pair. Native got zero and exchanging the training labels got three. Aligned finished 4/24 individual replies exactly through EOS, down from 12/24 with native release. It preserved six of eight previously exact constructed stops. No arm completed both replies of any reserved pair. The official held evaluation stayed sealed. [Per-reply source ends, original IDs and first errors](evidence/ordinary.tsv)

## What changed

[codex] A 4,188-byte integer artifact learns two 512-coordinate prototypes from the frozen V3 model's last-layer carry after the supplied first sentence. Each training row contributes once to its class. CUDA fits signed means and the ordinary V3 client compares both integer L1 distances. The closer prototype requests EOS or one token at the verified successor of the original first-user interval. Only that one advance is assisted. The next model step consumes the committed ID through the ordinary recurrent path. Neither the native writer nor the trunk weights changed. Both labeled fits used identical ordered coordinates and budgets and were frozen before scoring. [Registration](SHEET.md) · [Portable and CUDA operator](head/README.md)

## Measurements

[codex] Each pair contains one reference that ends at the release and one that continues. These are distinct original human conversations with genuine history. Current-question length and copied-sentence length match exactly within each pair. Fit and reserve come from the public TRAIN corpus, with separate dialogue records, source components and normalized question families. The histories and sources also change across each pair, so this experiment does not identify a causal effect of the question wording alone. [Cohort and selection](data/README.md)

| [codex] Reserved arm | Correct first ID on stop | Correct first ID on continuation | Both first IDs | Replies exact through EOS |
|---|---:|---:|---:|---:|
| Native after first copy | 12/12 | 0/12 | 0/12 | 12/24 |
| Aligned head, verified successor | 4/12 | 6/12 | 1/12 | 4/24 |
| Aligned head, advance disabled | 12/12 | 0/12 | 0/12 | 12/24 |
| Label-exchanged head, verified successor | 8/12 | 6/12 | 3/12 | 8/24 |

[codex] On six reserved continuations, the aligned head emitted the correct first token. The next free token was wrong in five. On row 70 the first wrong offset moved from 35 to 37, where the native writer emitted ID 265 instead of 634. The other six continuations still failed at release. Eight formerly exact stops gained a first error at release. On all 15 eligible reserved wrong-address trials the alternative occurrence carried the same token ID. Eight actually elected advance and all eight refused it, reproducing the native output. Across both splits, all 27 exercised wrong-address advances out of 49 eligible trials fell back to the native outcome. [Outcomes and controls](evidence/summary.json)

[codex] TRAIN fit reached 41/48 correct first IDs and 18/24 both-correct pairs compared with 24/48 and 0/24 for native. Aligned TRAIN exact replies were 20/48. On the eight constructed pairs, aligned finished 6/16 replies exactly versus native 8/16. On the previous six natural pairs, aligned finished 2/12 versus native 5/12. No aligned continuation on any panel was exact.

[codex] Physical capture took 134 seconds. Each fit took 0.11 seconds including launch. The 373 cold ordinary-client invocations took 133 seconds on Wick. GPU tail replay took seven seconds on the owned RTX 4090 with zero rental spend. Each active model plus its head is 30,274,208 bytes, or 30,539,875 including the unchanged tokenizer and manifest. The latter excludes executable and working memory. Native and advance-disabled controls share the same first source copy. These timings measure this instrument and say nothing about large-scale training throughput.

## Checks run at the head

[codex] Native finite, historical positive and label-permutation controls passed before enrolled evaluation. Signed TRAIN tape and model pins, separate head freezes, and full row coverage were checked. A portable Rust witness matched both CUDA distances and action on all 200 row/head combinations. The independent grader checked copy authority, native state, original IDs, source claims, post-advance feedback, complete emitted sequences, process exit, stop and response bytes on all 373 runs. The pinned compact CUDA kernel replayed every ordinary tail conditional on its first committed ID and matched all 373 exact token sequences and stop reasons. Across 163 distinct row/first-ID combinations, 97 ended directly, and 66 device rollouts proposed a further 4,581 IDs. Complete output parity includes incorrect replies. [Device receipt](tail/result.json) · [Replay procedure](tail/README.md) · [Restore instructions](RESTORE.md)

## Skills used

[codex] The native-space-cycle skill guided the frozen integer state, bit-identical replay oracle and lossless serialization. The independent FIT and two top-session releases preceded their corresponding phases. [FIT](FIT.md) · [Capture](GO-CAPTURE.md) · [Serving](GO-SERVE.md)

## Still open

[codex] Keep this head opt-in. Readback of the frozen CUDA scores shows that the continuation has a higher advance margin than its paired stop on 21/24 TRAIN pairs and only 5/12 reserved pairs. Thus even changing the decision threshold cannot recover both actions on the seven reversed reserved pairs. The score is EOS distance minus advance distance. Next test whether the representation distinguishes requested answer extent when the article, source sentence, and history are held fixed and only the user instruction changes. [Frozen margins for all 72 rows](evidence/margins.tsv)

[codex] Choose any new projection using development data and protect stops before opening a new reserve. Advancing the cursor for additional tokens cannot correct a false continue. Unsupplied source selection, equal-byte longer-context counts, open-ended useful replies and ordinary-device/browser qualification remain separate open gates.

## Plain summary

[codex] The client read the right source token when the trained head requested a valid advance. The fitted rule often advanced when the human answer was already complete. It also left the ordinary writer to generate the rest of the answer, which failed on every continuation. This bounded experiment supplies an exact interval and gives no milestone or conversational quality advance.
