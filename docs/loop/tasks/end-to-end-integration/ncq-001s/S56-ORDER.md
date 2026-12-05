# S56 ORDER | Native query-conditioned source-election gradient isolation

Frozen protocol committed before code, optimizer work, and frozen-checkpoint run. Isolated branch ncq/001s56-query-source-election-20261203 derives from S55 head 8eb180528. Original frozen model SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e; tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. S21 TEST sealed, and prior receipts untouched. No production code, source-address targets, semantic actor rules, softmax, transformer, reranking, or checkpoint promotion.

## Training and identity partition

Train source identity articles [0,2,3] (24 samples), both queries, both source orders and both value swaps. Divide by 12 into two disjoint groups of 12: first-presented query when queried side equals reverse flag, otherwise second-presented query. Source-only frozen original S36 copy_only WQ/WK gradients from genuine original correct next-token BPE, not gold source memory index. Sum first and second gradients separately and divide each 12-row group by 6 toward zero. Preserve group SHA256, squared norms, dot product, cosine and complete same-passage paired query gradient comparisons. Compare combined first/second to original 24-row divided by12 and report integer rounding differences. Full original coarse+fine gradient on all 24 source examples divided by12. Ordinary calibration original fine gradient from the S51 four predetermined calibration sentences divided by4, then quarter into original fine. No per-example score-address backprop.

## Fixed native arms, preregistered before any result

Six original native models from byte-identical frozen checkpoint and fresh AdamW moments. Each performs 128 full original native AdamW steps (lr_q8=512, wd_shift20, eps16, seed56, sparse_skip=true, learn_pkm_keys=true) with frozen original gradients:
1. zero: all-zero gradient;
2. source_reverse: negate historical balanced original 24-row WQ/WK gradient divided by12;
3. balanced_source: the sum of the separately normalized 12-row first and second group gradients, divided by2 toward zero;
4. first_only: only first-presented 12-row WQ/WK gradient divided by6;
5. second_only: only second-presented 12-row WQ/WK gradient divided by6;
6. second_plus_readout_ordinary: second_only WQ/WK plus original full-panel coarse+fine original next-token gradients and quarter ordinary fine-gradient calibration.

No post-result tuning. Source address annotations for read-only evaluation only, never to choose gradient or score intervention. No alternative serving inference.

## Frozen assessment

Reuse exact S55 actor pairs: source TRAIN [0,2,3] 24, strict gradient-heldout [1,4,5] 24, extra identity [6] eight, alternate lexical phrasing on articles [1,4,5,6] 32. Full real original native 88 prompts per arm = 528 original step/fast prepared readouts with source rank, top8, strictly positive source sparsemax, gold-target copy vote, source-key lag, original 64 mixed coarse scores + selected fine scores, original native full/coarse/fine NTP parity. Classify first/second presented fact separately, and verify complete reciprocal episodes. Independently score original four unrelated ordinary text prompts and full sixteen S55 unrelated ordinary sentences. Original model and tokenizer frozen, S21 untouched.

## Hard gates

A. Six full 128-step original native arms, frozen SHA256, sealed S21, preflight tests, 528 original native parity rows, independent immutable receipt audit, first/second source-gradient norms and dot products.
B. Second-presented genuine original greedy next-token success at least 1/12 in strict heldout for second_only or second_plus_readout_ordinary, with no oracle.
C. At least 3/12 complete reciprocal strict-heldout episodes across at least 2 identities and 3/12 complete reciprocal strict lexical-heldout episodes across 2 identities.
D. Gold-source strict positive sparsemax and actual gold copy vote count on second-presented strict-heldout increase versus balanced_source while first-presented strict positive support remains >=8/12.
E. Original four AND extended sixteen unrelated ordinary next-token losses each <= matched zero. Strict heldout and lexical NTP <= balanced_source and TRAIN loss beats zero plus matched reversal.
F. Full semantic qualification requires ALL gates. Otherwise no model/optimizer/serving promotion. First/fact query results are preregistered for S56, not posthoc, and historical S25 identity fixtures are not pristine program-wide blind tests.

One pinned original native Mac execution after tests, original evidence hash and independent read-only audit, full report pushed to dependent draft GitHub PR. Never bypass canonical main protection.