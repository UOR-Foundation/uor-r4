# [codex] A learned source read on human questions sharing a passage

## What did not work

[codex] The trained reader recovered **0 of 32 original starts on development**. Among 16 same-passage question pairs, neither aligned nor exchanged supervision recovered both starts, both spans or both complete replies on fit or development. On development the stock and aligned arms both missed at token one on 29 replies and token two on three. They were different replies in two cases. The aligned reader also intervened on two of 32 open-ended donor prompts, changing both replies. The promotion gate failed. The ordinary client keeps the reader opt-in. [Paired results](evidence/aggregate.json)

## What changed

[codex] Added a 200-byte integer reader that selects an original-token source interval using local positions of exact matches to the question. Two learned Manhattan prototypes compete for entry and two for the end. Wick searched prototype coordinates on TRAIN only. The portable host constructs shared integer feature words, CUDA scores candidate parameter updates, and the host selects the deterministic winning update. End training receives the true start; at serving the reader must select both boundaries. The V4 lexical writer remains the frozen 10.2M-weight parent throughout. These fits changed the reader's weights. They did not train a new language trunk. [Pre-registration](SHEET.md) · [Native reader](../../../../../crates/uor-r4-native-vector/src/source_reader.rs)

[codex] The client takes the unchanged current user text. It locates a final question ending in a question mark, splits at a preceding sentence boundary, and uses original token IDs on both sides. This restriction misses valid natural questions. On development, 28/32 grounded prompts yielded a split and only 24/32 had the published question boundary. Taking all bounds together, copying from the annotated span could reproduce the lexical answer on 26/32 sides or both sides of 12/16 pairs. The original targets use up to 31 lexical tokens plus EOS; we raised the initial 16-token bound before the fit to preserve those longer answers. All rows remain in the grade. [Data receipt](evidence/data.json) · [Data and historical exposure](data/README.md)

## Measurements

| [codex] Ordinary arm | Fit starts /32 | Fit full spans /32 | Fit replies exact through EOS /32 | Development starts /32 | Development replies exact through EOS /32 | Development donor replies changed /32 |
|---|---:|---:|---:|---:|---:|---:|
| Frozen writer | — | — | 0 | — | 0 | 0 |
| Aligned read, release to writer | 4 | 1 | 0 | 0 | 0 | 2 |
| Exchanged read, release to writer | 0 | 0 | 0 | 0 | 0 | 2 |
| Aligned read, force EOS at predicted end | 4 | 1 | 1 | 0 | 0 | 2 |
| Exchanged read, force EOS at predicted end | 0 | 0 | 0 | 0 | 0 | 2 |

[codex] The stock-release arm moved the first wrong token later on four fit replies and earlier on one. In the single fully copied fit answer the reader selected original prefix addresses [133,137). The writer then proposed ID 80 at position 5, where EOS (1) was due. Emitting EOS at the predicted end recovered that fit reply. On development, case 76 moved from token 1 (expected 223, got 340) to token 2 (expected 24, got 10); its chosen interval [105,122) missed the annotated [80,87). Case 86 moved from token 2 to token 1 (expected 223, got 771). The other 30 first-error positions stayed put. Original-token agreement at one step can happen at a wrong address. All open-ended exact figures compare against one donor reference. This unit collected no human ratings. [Aggregate and row changes](evidence/aggregate.json)

[codex] Five development targets shared their entire eight-coordinate entry vector with an earlier address. Eight fit targets had the same problem. Those later addresses cannot win the implementation's tie rule for any values of the learned prototypes. Combining address eligibility with those collisions limits either split to at most 8/16 complete source pairs. That bound still permits more than the observed zero. On development 17 of the 18 targets with a unique entry vector lost to a higher-ranked or earlier tied rival under the fitted scores. Two development questions also exceed the 64-question-token bound. Within the 14 development pairs with a common nonempty source, the two questions never produced identical full entry arrays. Question information reached the reader, but the chosen geometry and scores rarely put the supported value first. [Collision analysis](evidence/collisions.json)

## Checks run at the head

[codex] The learned physical finite recovered four starts and four variable-length spans. Exchanging the reference spans scored zero. Erasing terminal prototypes retained all four starts and reduced exact spans to two. The empty source abstained. Grader controls included reciprocal targets, finite positive replies, wrong source, false EOS, cap, bytes and missing rows. The initial non-author review vetoed the one-token-only fixture. [Finite evidence](evidence/finite.json) · [Pre-run review](FIT.md)

[codex] On Wick's RTX 4090, 640 ordinary replies (five arms on 128 histories) passed artifact, roster and source identity checks. The independent stock CUDA path matched the unmodified vocabulary proposal and carry/shift state at 6,672 distinct causal prefixes spanning 17,584 observed recurrent boundaries. Both reader fits matched the portable original addresses, IDs, cursor and release on every physical replay. Stock traces for all 128 rows reproduced unit 4402 byte-for-byte after canonical JSON serialization. The measurement took 3 min 39 s including ordinary capture and physical replay. Rental cost was zero. The restored Wick archive verified 170 files, and the private Hub readback of the aggregate matched its SHA-256. [Restore receipt](evidence/restore.json)

## Skills used

[codex] Native-space-cycle specified the integer state, lossless trained parameters, shared coordinate construction and exact comparisons. This diagnostic shares host-constructed feature words with CUDA. The stock writer exposes its vocabulary proposal and carry/shift fingerprints; its cubin does not expose independent per-step internal route or memory-key traces. These measurements cover the observed states and client outputs.

## Still open

[codex] This is an opened development panel with prior exposure, and the small fit sees 15 supervised grounded pairs. Freeze this exact-contact reader as a negative diagnostic. A further coordinate search cannot distinguish equal vectors. The next existing implementation worth testing on real question pairs is the ordinary native writer's multi-timescale recurrent carry. Claude's full-TRAIN study has a matched banded and unbanded design at D1024/L6, including the banded initialization. Verify the artifacts and operator parity, then compare real and exchanged questions on identical passages: both supported original tokens must outrank the partner and the strongest vocabulary rival, and actual self-generated replies must improve on separate passages. Include open-ended prompts. The current result supplies no measured language advantage for the banded model. The M2 qualification and general conversation remain open. [Carry study](https://github.com/R4-Laboratories/uor-r4/pull/198) · [M2 acceptance](../../../../roadmap/items/m2-train-grounded-replies.md)

## Plain summary

[codex] A small trainable reader learned where to begin and end a copy in planted examples. On actual questions it recovered one complete source span during fit. It found zero correct starts on development, and forcing the writer to stop recovered no development replies. Correct answer selection is still the obstacle on this panel.
