# Learning when to continue after a human answer span

## What did not work

[codex] Three real native updates changed 1,718,178 of the frozen checkpoint's 15,130,880 learned words in the aligned arm. They changed **zero first free tokens** across the 12 natural replies and 16 constructed regression replies. Every checkpoint finished 2/6 reserved natural replies exactly through EOS and passed 0/3 reserved pairs. The fit rows themselves remained 3/6 exact and 0/3 pairs. Both trained arms preserved all eight correct stops on the earlier constructed panel. The registered transfer gate failed. [Fitted aligned replies](evidence/aligned-natural.json) · [Parameter movement](evidence/weights.json)

## What changed

[codex] We trained the full native V3 state on the release decision after an authenticated span. Both arms reopened the same step-3422 UORBFY03 model and original integer Adam moments. Each processed the same three natural pairs in the same order. Every whole-role row supervised exactly one next ID following the copied period. Aligned used the human reference, and exchanged assigned the partner's EOS or continuing ID to the same prefix. Each endpoint performed three full native updates, six labels total, ending at global step 3425. The longest fit prefix had 3,769 IDs. The CUDA kernel processed each full row without resetting state at the historical 257-token boundary. The ordinary client received the original question, its actual history, and the pinned first-span address. It generated subsequent content freely. [Native trainer](trainer/README.md) · [Update records](evidence/updates.json) · [Endpoint identities](evidence/endpoints.json)

[codex] Across 83,568 official QuAC TRAIN turns, the source census identified 25 candidate same-occurrence sentence-release pairs. We chose three fit and three reserved pairs before scoring, with disjoint source and wording components and exactly matched stop/continue question-token length histograms **within each partition**. The questions and earlier dialogue differ within every pair. Action is inferred from the human answer extent. Historical checkpoint exposure beyond the screened rosters remains unknown. Additional source screens covered 130,319 SQuAD questions and 108,647 CoQA turns. SQuAD had zero same-site shorter answers ending in a period among the qualifying proper prefixes. CoQA's sole token-matched upper-case continuation split an abbreviated US senatorial title. That candidate supplied no sentence-release pair. [QuAC selection](QUAC-RELEASE-CENSUS.md) · [Additional corpus census](supplement/supply.json)

## Measurements

| [codex] Endpoint | Fit exact through EOS | Reserved exact through EOS | Reserved pairs with both release IDs correct | Prior stop replies kept |
|---|---:|---:|---:|---:|
| Frozen | 3/6 | 2/6 | 0/3 | 8/8 |
| Aligned | 3/6 | 2/6 | 0/3 | 8/8 |
| Exchanged | 3/6 | 2/6 | 0/3 | 8/8 |

[codex] On the first reserved pair every arm emitted newline (ID 201) at zero-based offset 32. The stop side required EOS, and the continuation side required the token for “ While” (2999). Both replies eventually reached cap 128. On the second and third pairs each arm stopped correctly on one side and prematurely on the other, at offsets 33 and 37 where “ She” (341) and “ M” (379) were needed. Two of 12 full natural emission sequences changed after training relative to frozen in each trained arm; their first errors persisted. The 16 constructed sequences were identical to frozen. [Frozen replies](evidence/frozen-natural.json) · [Exchanged replies](evidence/exchanged-natural.json) · [Regression scores](evidence/aligned-summary.json)

[codex] The three reserved continuation tokens belong to vocabulary groups 39, 11 and 2. The aligned writer selected groups 0, 3 and 3. Within their own groups the correct tokens ranked first, first and second respectively; the frozen ranks were first, second and second. None of the three desired groups appeared as a continuation label in the fit set (groups 26, 21 and 50). Relative to exchanged labels, aligned improved the original target's Q48 score margin over the partner on three of six reserved replies, including one of three continuations. These descriptive contrasts do not establish transfer. Aligned and exchanged differed in 569,881 learned words, including 513,288 product-key memory values. Both checkpoints serialize to 30,270,020 bytes. Each fit took 43 seconds on Wick's own RTX 4090. Both fits together cost $0 in rental fees. [Aligned release scores](evidence/aligned-margins.json) · [Exchanged release scores](evidence/exchanged-margins.json) · [Parameter census](evidence/weights.json)

## Checks run at the head

[codex] At all 84 release transitions, the ordinary client recorded the exact copied IDs, source bounds, causal count, before/after state digests and first free ID seen in the independent CUDA replay. Re-executing the production Rust step from the captured preceding state reproduced every carry and shift word, ordered memory read, hidden coordinate, vocabulary-group score, winning fine score and emitted ID. The client exposes its state digests and token; the detailed route comparison uses the Rust and CUDA traces. Positive and planted-negative readbacks ran on a previously sealed capture before evaluation. The finite trainer verified registered EOS/content masks and exact coarse/fine gradients, no gradient for an empty device mask, long original-row capacity, and optimizer restart. Raw captures, inputs, code, endpoint models and both moment sets were force-restored and verified. [Route receipts](route/README.md) · [Independent FIT](FIT.md) · [Restore instructions](RESTORE.md)

## Skills used

[codex] The native-space cycle supplied the train/serve replay contract for release, original native optimizer state and lossless endpoint readback.

## Still open

[codex] The original user source already contains the correct next token at the address immediately following the supplied first span on **all six natural continuing replies**. Choosing between EOS and that verified source successor covers all 12 observed release targets as a reference calculation. The choice itself remains unlearned. A useful next training comparison is a shared geometric decision to stop or continue copying, trained across diverse real source occurrences, with exact writer, copy-disabled and wrong-address controls and protected ordinary stop/continue replies. It should be tested on fresh independent human exchanges and accompanied by an ordinary stock-client measure of source entry. This pilot supplied the first interval and used inferred actions, so broader conversational usefulness and unsupplied source selection remain open. The separate longer-context count comparison still needs a fitted artifact, matched exposure and ordinary serving. [Source successor check](evidence/successor.json) · [Count comparison inputs and missing paths](COUNT-COMPARATOR.md)

[codex] A follow-up input census used the whole QuAC TRAIN file. After excluding the known source components and all six pilot records, the 4,096-ID bound admits 806 natural continuations and 13,724 terminal rows with a previous anchored human answer. Further excluding known question wording anywhere in the history leaves **410 continuing and 6,980 terminal candidate rows**. The continuing rows span 335 source components. These are upper bounds before manual sentence checks, balanced matching and a fresh independent split. They provide a concrete source for the next fit and retain the limitation that annotation extent supplies the label. [Next-fit census](supply-next/aggregate.json)

## Plain summary

[codex] The weights trained, saved, reloaded and ran through the ordinary client. Swapping the training labels changed hundreds of thousands of learned words. Neither label assignment changed the first wrong token. The next training target can distinguish stopping from following the source cursor using one shared decision across many different next words.
