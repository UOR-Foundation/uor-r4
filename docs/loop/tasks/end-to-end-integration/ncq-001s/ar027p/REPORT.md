# AR-027p: matched original next-BPE correct/wrong target causal read-copy gradients

**Actual frozen native experiment completed; independent saved-only original integer audit PASS. Semantic model promotion remains FAIL.** Original UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and original ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Native original masked next-BPE objective on 24 original TRAIN actor questions articles0/2/3, both actor sides, fact orders and value swaps. Each identical input was replayed with correct BPE target and deliberately wrong BPE target (the OTHER actor's original next-BPE), so 48 native original BPTT calls per topology, ring1 and ring7. No parameter update, forbidden runtime operator, score-gradient mutation, physical source index oracle, sealed S21 TEST or promoted model.

## Exact frozen readout comparison

The original native KV read/cache/selection was held identical between correct and wrong target gradients for each input. A read-only research harness emits every actual native selected writer key position, original Q15 positive sparsemax weights, support, read_dp and copy_dp, combined dp=read_dp+copy_dp and original centered dz=dp-floor(sum(dp)/k) at the final supervised next-BPE credit step. Original copy gate and cursor states are recorded. Independent saved-only auditor verifies 24 unique TRAIN inputs paired with BOTH targets, exact frozen input hashes and actual wrong BPE distinction, identical physical selection/sparsemax support/weights across target choices, physical writer causality, the original 48 credit calls per topology, original integer gradient arithmetic, and immutable no-promotion seals.

| 24 original TRAIN input comparisons | Ring1 | Ring7 |
| --- | ---: | ---: |
| Different read_dp under correct vs wrong BPE supervision | **24/24** | **24/24** |
| Different copy_dp under correct vs wrong target | 3/24 | 0/24 |
| Different centered dz under correct vs wrong target | **5/24** | **0/24** |
| Same selected writer keys and original sparsemax weights for both targets | 24/24 | 24/24 |
| Original positive support k=1 in both target conditions | 19/24 | 24/24 |
| Correct queried actor's physical key has positive support | 2/24 | 0/24 |
| Wrong actor's physical key has positive support | 1/24 | 0/24 |
| Fixed protocol-prefix writer key has positive support | 24/24 | 24/24 |
| Correct original BPE target aggregate TRAIN native loss | 49,551,202 | 50,434,738 |
| Deliberately wrong original BPE target aggregate TRAIN native loss | 50,332,931 | 50,492,243 |

**Critical interpretation:** The original language prediction loss contains target-sensitive readout credit: switching between the actual and deliberately wrong original BPE changes read_dp in EVERY observed training case. Copy dp is mostly independent of target, changing in only three cases under ring1 and zero under ring7. However, the target-dependent readout information does not survive score-gradient centering for singleton selected source supports, which are 19/24 ring1 and 24/24 ring7. Only five ring1 questions have nonzero differential dz, and the queried actor's physical source participates in sparsemax-positive support in only two original questions. Native physical candidate selection is independent of the chosen supervision target, as required for causal forward inference. Merely widening support or editing loss arithmetic would not automatically make actor-source ranking semantically correct.

These are true original *training split* gradient diagnostics, not new trained model results, not generated-BPE successes and not proof that the original loss alone can achieve semantic binding. No source-address labels were used by the optimizer, and no gradient intervention was performed. Strict semantic promotion gates remain unchanged and unpassed, with original historical 0/12 reciprocal source bindings and no new checkpoint.

## Reproducibility and next falsifier

Frozen preregistration ORDER.md committed before the experiment. Actual native optimized-release run on Wick (original native vector crate through standalone AR027d harness) completed with 51 JSONL rows per topology, zero exit codes. Both original checkpoint/tokenizer SHA256 verified, per-run JSONL and stderr SHA256 passed, and raw receipts byte-matched on mirrored Plexpool. A first focused compile exposed a missing AR027o read-only struct because that research PR had not yet merged; its exact read-only type and trace push were carried forward in isolation from the pending branch, without changes to native original integer read/copy backward arithmetic, and focused native offline Cargo check/build passed. Independent audit.py and evidence/paired-correct-wrong-credit.json reproduce the exact saved per-source dp and dz arithmetic. The auditor does not reexecute R4 forward or native BPTT.

**Next experimental falsifier:** Using the same actual original native Q64/K64 and training-only read-copy credit records, evaluate actor-source relative gradient direction *before sparsemax centering* for each query under correct and wrong BPE targets, and test whether source-specific readout signal aligns with the actor-conditioned key difference. Crucially separate the **loss-derived differential readout signal** from the **forward geometric ranking** and do not use physical writer labels as a training target. Only then evaluate a preregistered opt-in geometric mechanism with real original next-BPE generation, reciprocal physical source election and ordinary4 nondegradation. No source-address teacher, no new model promotion.
