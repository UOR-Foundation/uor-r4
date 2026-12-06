# AR-027k: Frozen native physical actor-question score contrast

**Disposition: actor questions change native Q/K source scores, but reciprocal physical binding FAILS.** Saved-receipt-only original native UORBFY04 Q/K score analysis using frozen checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Original TRAIN article0/2/3 both actor sides, fact orders and swaps, 12 matched pairs per topology. No native training, inference modification, source-label teacher or new promoted model.

## Exact physical score decomposition

For the two native actor questions, let m0 be score(q_actor0,k_actor0) minus score(q_actor0,k_actor1), and m1 the analogous physical-key difference for q_actor1. Define C=(m0+m1)/2 and D=(m0-m1)/2. Correct reciprocal source selection requires m0>0 and m1<0, equivalently D>|C|. All margins here were recomputed directly from the saved original native Q/K physical scores and original writer/value positions. Source labels only grade this receipt; they do not alter the model.

| Original TRAIN measurement across 12 actor-question pairs | Ring1 | Ring7 |
| --- | ---: | ---: |
| Both actor queries favor the same physical actor source | 12/12 | 12/12 |
| Correct reciprocal source binding | **0/12** | **0/12** |
| D positive, correctly directed contrast | 7/12 | 9/12 |
| Median absolute common preference C | 63,461.25 | 65,416 |
| Median absolute actor discrimination D | 6,197 | 6,325.25 |
| All shared physical memory keys change score between questions | 12/12 | 12/12 |
| Mean absolute actor0 source score change | 10,179 | 12,347.83 |
| Mean absolute actor1 source score change | 13,209.83 | 12,817.92 |

The native score does respond to which actor is queried, but it is insufficient to overcome strong common source preference. Earlier top1 source winner was invariably the fixed protocol-prefix key, and score rescaling could not correct actor-source ordering. The strong common physical source preference sometimes follows fact order, but this is observation rather than proof of causal mechanism.

## Important limits and next falsifier

The original actor questions may have different token lengths. The auditor compares only the shared physical memory-value positions, and does not assume identical query-step indices. These are exact 64-dimensional native dot scores, but the underlying full Q64/K64 vectors were not saved in AR027j source ranking receipts. Their cosine, norm and exact geometric direction cannot be inferred from score values alone. Next stage should collect full original Q64 vectors for both actor questions plus both physical actor-key K64 vectors, and measure vector displacement and actor-source direction in original integer arithmetic. Keep labels only for evaluation, no source oracle, and no S21 TEST. Original semantic model promotion still rejected.

Original native prepared-model source receipts: /mnt/nvme2tb/r4-research/run-logs/ar027j-native-fullscore-ring1.jsonl and ar027j-native-fullscore-ring7.jsonl; both SHA256 verified and byte-identically mirrored to Plexpool. Independent saved-only audit in audit.py and evidence/paired-actor-margins.json verifies frozen original inputs, 27-record source census per topology, 12 paired actor questions, source-address consistency, rank recheck and signed common/differential margin. Audit reproduces exactly. No GPU rental or checkpoint.
