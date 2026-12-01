# [codex] Does changing the question or the stated fact change the answer?

## What did not work

[codex] Both native checkpoints completed zero of 32 grounded development replies through natural EOS. With carry bands, 1/16 question pairs preferred both supported tokens to their partners at the first place the answers differed. On 0/16 did both actually win the full vocabulary election. The unbanded model scored 0/16 on both measures. The registered promotion gate failed.

## What changed

[codex] Compared two previously trained 21,734,468-byte UORBFY04 checkpoints through the ordinary client. Both had 248,807,424 input tokens and 2,531 updates. Band 1 includes the carry schedule and its associated initialization. We made zero new updates. The 64 human passage questions and 64 donor conversations are the same primary histories for both models. For the separate evidence control we changed only the year in the passage and left the question fixed. All eight pairs had equal input and answer token lengths within each pair. They represent eight distinct passages across four article components. The client received neither an answer prefix nor a source pointer. Only the diagnostic evaluator could receive the common prefix of the two references. [Pre-registration](SHEET.md) · [Interpretation](analysis.md)

## Measurements

| [codex] Grounded development, 16 pairs | Unbanded | Banded |
|---|---:|---:|
| Both answers preferred to their partner at first divergence | 0 | 1 |
| Both beat the full vocabulary | 0 | 0 |
| Pairs changing at least one learned memory address | 16 | 16 |
| Question-dependent winner changes within a pair | 0 | 3 |
| Space wins at divergence, out of 32 sides | 32 | 29 |
| Own target median rank, full vocabulary | 133 | 132.5 |
| Actual first error at token 1 / 2 | 27 / 5 | 27 / 5 |
| Complete self-fed replies through EOS | 0/32 | 0/32 |

[codex] For side 89 the first error moved from token 1 to token 2. For side 67 it moved from token 2 to token 1. All other positions stayed put. Space was itself the correct divergence token on some sides. Band 1 improved the supported token's rank on 13 sides and worsened it on 11; its median rank shift was zero. The counts of 231 versus 485 changed layer-head address sets have denominator 768 per checkpoint. A head addresses learned global memory rows. This does not establish retrieval of the passage location or correct token. [Primary comparison](evidence/primary.json)

[codex] On the fixed-question year edit, the unbanded model changed its learned memory address set on 2/8 pairs and the banded model on 8/8. Both changed carry and shift on 8/8. The supported year gained relative to the alternative in 3/8 versus 5/8 paired contrasts. Neither model preferred both correct years on any pair. With the common answer prefix supplied, the full-field winner changed on 0/8 versus 1/8 pairs; neither checkpoint elected both correct tokens on any pair. Only two of the 16 divergence probes in each arm were reached in free generation. Without assistance both arms completed 0/16 replies and all ran to the cap. One first error moved from token 2 to token 1. The other 15 stayed at token 2. [Evidence intervention](evidence/crossover.json)

[codex] In 32 open-ended development conversations, unbanded generated 19 distinct byte strings and stopped naturally four times. Banded generated 26 distinct strings and stopped naturally six times. One banded response contained invalid UTF-8. We produced a private blinded human ballot. Human usefulness and prose ratings are uncollected. [Donor aggregates](evidence/donor.json)

## Checks run at the head

[codex] Five grader tests check assignment direction, election, exact stop, and replay identity. The two observer tests and independent pre-run review exercised the address hook. The physical capture compares ordinary free responses with an independently self-fed stock CUDA implementation. At all 576 probes an independent portable implementation verifies the stock winner, carry and shift fingerprints and 192 ordered memory slots. All 110,592 slot comparisons agreed. Verified the sealed tape, regenerated the aggregates, verified the blind ballot against both original captures, extracted and checked the 682-member private Wick archive, and downloaded the aggregate from its pinned private Hub revision. [Replay receipts](evidence/parity.json) · [Restore receipts](evidence/restore.json). [Pre-run review](FIT.md) · [Verification procedure](verify.sh)

## Skills used

[codex] The native-space-cycle skill supplied the original-ID, typed state and portable/device replay requirements. The measured native state includes Q15 token coordinates and recurrent carry, shift history, product-key memory reads and the two-stage output election.

## Still open

[codex] The existing writer cannot reliably turn a change in the visible question into a correct first distinctive token. A changed address does not identify the cause. A bounded next test can keep the words after an edited fact identical and exchange the two native recurrent states immediately after the edit. Measure whether the output preference follows the state in both directions, with identity and neutral-edit controls. If it does, compare updating only the native output weights against updating the whole unrolled native model at equal exposure. Require a tiny fit set to produce both supported answers through EOS before scaling or opening a fresh natural test set. Count source, vocabulary competition and ordinary generation separately. M2 and open-ended conversation remain open.

## Plain summary

[codex] A trained state reacted when the question changed. Its most likely output was usually still a space, and neither checkpoint finished even one of the 32 grounded answers. This pilot gives no reason to increase the budget for carry retention alone.
