# [codex] Answer loss reaches both recurrent fact writes on the crossed TRAIN passages

## What did not work

[codex] The measured gradients leave open which fact the trained model would use in a reply. Both the requested and the other factual span contributed signed gradients and changed effective key and value updates in every true-target lane. In the fixed-target question comparisons, the later fact had greater absolute summed parameter-gradient magnitude in all three banks under both questions in all six comparisons. The question swaps also moved the loss boundary by six original IDs for rank and one for date. Span widths and distances differ, so these observations leave question-specific attribution unresolved. Asked-fact omission left the query diagonal update identical in four true-target lanes, even though each lane had nonzero query credit and changed query shear words. No model was fit, no replies were generated, and M2 remains open. [Omission results](evidence/omission.json) · [Signed trace reader](reading/)

## What changed

[codex] The stock banded UORBFY04 kernel on the frozen 4408 crossed checkpoint ran a single first-discriminating original-ID loss after a common teacher prefix in each lane. The 36 true-target lanes crossed two TRAIN passages, three question wordings, both requested slots and three fact conditions. The 12 separate canonical lanes held target and rival IDs fixed while changing the question or one factual span. For each question, an edit changed only its annotated fact tokens and kept coordinates and distances fixed. The layer-index-4 observer logged every input position, including the incoming future carry, gated key/value binding, projection adjoints and actual signed parameter contributions. The optimizer diagnostic then compared a full update, a source-only update, and a full update with one span's contributions removed. Each started from the same parent and zero moments and used the stock integer optimizer. [Registration](SHEET.md) · [Independent FIT](FIT.md) · [Panel checks](panel/README.md) · [Device schema](device/README.md)

## Measurements

| [codex] True-target passage and requested slot | Lanes with both effective key and value updates changed by requested-span omission | Key words changed | Value words changed |
|---|---:|---:|---:|
| Rank A | 9/9 | 176–215 | 218–280 |
| Rank B | 9/9 | 430–499 | 548–716 |
| Date A | 9/9 | 549–615 | 687–811 |
| Date B | 9/9 | 672–861 | 909–1,095 |

[codex] Every question wording and requested-slot combination passed in all three passage conditions. Every preterminal input position carried nonzero incoming same-layer carry credit, and the gated bound adjoint was nonzero at every input position. Both source spans had nonzero credit in each signed adjoint and all three signed parameter banks. Across the full 36-lane sum, removing requested spans changed 267 key, 303 value and 88 query words. Removing other spans changed 262 key, 274 value and 85 query words. Source-only updates moved all three banks on every lane. [Omission results](evidence/omission.json)

[codex] In the fixed-target set, the question switch changed the signed gradients at both facts in all three banks in 6/6 comparisons. True-target rival-only edits changed both facts' signed gradients in all three banks in 12/12 comparisons while the supervised ID stayed fixed. The fixed-target set repeated that sensitivity in 8/8 edits. The later span kept the larger magnitude whichever question was asked. [Independent signed readback](evidence/signed-readback.json) Whether training can turn that sensitivity into the correct ordinary-answer association is a separate decision. [Signed trace reader](reading/)

## Checks run at the head

[codex] All 48 TRAIN observation lanes reproduced the full stock CUDA gradient, loss and carried state. Per-token contributions reconstructed each monitored stock gradient word. The nearby, delayed and zero-mask finite GPU fixtures agreed with independent Rust on every flat gradient, carry and shift word, loss and supervised count. Both positive controls changed every typed optimizer slice when omitting the earlier source. The zero mask gave zero loss, zero signed adjoints and zero parameter changes while preserving the forward state. The compact optimizer probe agreed with the full stock optimizer on 18,432 planted words. Two SM89 machine-code scans decoded 82,328 stock and 83,240 observed instruction slots, with no PTX. The first observer scan refused three unlisted instruction forms. The retained disassembly and updated scanner account for each as a local memory load, uniform register move or uniform byte permute. [Device checks](device/README.md) · [Optimizer finite receipt](evidence/optimizer-finite.json)

[codex] Wick retained the run after 2 minutes 26 seconds of owned RTX 4090 time and zero rental cost. A fresh ZFS restoration checked all 532 archived members and all 25 GO pins, rebuilt and independently verified the TRAIN panel, and reconstructed full, span-only and omitted signed gradients for 36 true-target, 12 fixed-target and three finite rows. The reconstructed tensors matched the original digests and their nonzero span counts agreed with the optimizer receipts. The compact aggregate was downloaded and authenticated at its pinned result-store revision. [Wick restore](evidence/restore.json) · [Store receipt](evidence/summary-store.json)

[codex] The initial registration in [PR 222](https://github.com/R4-Laboratories/uor-r4/pull/222) omitted the machine-readable lab and roadmap item. The publication branch adds those labels and retains the [original executed ORDER](evidence/executed-order.md) byte for byte. The FIT, physical run and release pins predate this metadata correction.

[codex] Fresh review found that the finite grader accepted a corrupted zero-mask receipt reporting loss 7 and one changed parameter. The original sealed run recorded zeros. The repaired grader rejects that corruption and each of eleven single mutations, including a positive with zero loss. Its four unit tests pass on Wick and all seven original readbacks reproduce byte for byte.

## Skills used

[codex] Native-space-cycle guided stock integer state and optimizer checks, the unchanged UORBFY04 checkpoint codec, and the raw CUDA and Rust comparisons.

## Still open

[codex] The registered reachability gate passed in all four strata on this checkpoint. Review a matched comparison of write-only, query-only and joint native updates against frozen, with an independently composed passage roster and the ordinary writer. Test separately whether the edited fact changes the requested answer and leaves the other answer correct through natural EOS. Useful conversation, durable memory and M2 remain open.

## Plain summary

[codex] An answer's training signal reached earlier real fact tokens in all 36 TRAIN cases, and each asked fact made a measurable difference to what the stock optimizer would change in the recurrent write. The other fact also affected every case. The experiment shows that the model can receive an update at these positions. The next fit must show whether it can learn to use the right fact.
