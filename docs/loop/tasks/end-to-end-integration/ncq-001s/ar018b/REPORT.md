# AR-018b REPORT | Native R4 geometry responds to local language order, but fractality remains unproven

**Disposition:** COMPLETED expanded original frozen-native Mac corpus capture and independent multiscale arithmetic audit. **Order-sensitive geometric organization is measured; a universal intrinsic/fractal dimension, scale-free linguistic hierarchy, new model skill or recursive observer architecture is NOT demonstrated.**

## Negative interpretation before positive measurements

1. **There is no trustworthy single fractal dimension for R4 or language in these results.** The three estimators disagree substantially on the same writer and reader states. For ordered 64D writer keys, median **TwoNN ≈8.93**, median correlation-sum slope **≈3.81**, and median MST log-energy exponent **≈0.926**, but the predeclared stable-range MST dimension criterion passes on only **2 of 8 books**. For ordered reader queries, TwoNN ≈9.17 vs correlation ≈4.06; only 5/8 books have reportable MST dimensions. These cannot be reconciled into a universal dimension by choosing a preferred estimator after the fact.
2. **High-dimensional finite-sample calibration reveals estimator bias.** For 512 generated points, the known Sierpiński fractal has theoretical dimension log(3)/log(2) ≈1.585; measured MST ≈1.722 and TwoNN ≈1.493. Uniform square true dimension 2 yields MST ≈1.969/TwoNN ≈1.934, cube true dimension 3 yields MST ≈2.915/TwoNN ≈2.958. Crucially a known 64D independent-coordinate random cloud has **invalid MST-derived dimension** and TwoNN ≈35.27 rather than 64. Thus apparent R4 TwoNN values cannot be taken as precisely calibrated physical dimensions, particularly for 1024D hidden states.
3. **No convincing scale-free temporal hierarchy.** Normalized one-step writer-key distance is ≈0.954 for original prose but ≈0.933 for token-shuffled prose (random within-stream pairs normalized to 1). Similar inverted short-lag effects occur in hidden and lexical states; nearest states may result from recurrent smoothing rather than meaning. Finite MST slopes vary across sample sizes. Nothing shows a stable self-similar law across phrase, clause and document scales.
4. **No direct replication of the paper's n-gram embedding experiment.** Gromov et al., arXiv:2311.10217, hypothesize a fractal set sampled by natural-language n-gram embeddings; this test observes one frozen UORBFY04 network's causal states and projected keys, a different population with different estimator assumptions. Similar numerical values around 9 are not evidence of identical structures.
5. **No model progress on generated language.** The checkpoint, native serving rule and original tokenizer remain unchanged. No multilingual sample, actual new actor/value reciprocal generation, correct next-BPE credit training, ordinary4/16 improvement, learned recursive geometry or S21 TEST qualification occurred. AR-017's negative final-copy collapse still stands as a hard gate for future model promotion.

## Positive evidence: paired token-order sensitivity

The frozen original UORBFY04 network processed eight distinct Gutenberg prose works, each with exactly 256 native ByteBPE tokens and two equal-multiset controls: full token permutation and permutation of intact 16-token blocks. The collector saved **6,144 actual original reference+optimized native token steps** with exact parity and one-step physical writer lag. The analysis independently verified **8/8 source hashes, 8/8 selected excerpt hashes, 6,144 token IDs, 6,144 writer lag transitions, 43,008 representation-vector lengths and 8/8 static embedding-multiset invariances**.

Per-book TwoNN estimates, summarized as **medians of eight document-level estimates** (not dimensions proven by the paper):

| Native original representation | Original prose | Entire token order shuffled | 16-token blocks shuffled | Books original less than token shuffled |
|---|---:|---:|---:|---:|
| **64D writer candidate key** | **8.93** | **13.92** | **9.52** | **8/8** |
| **64D reader query** | **9.17** | **14.12** | **9.55** | **8/8** |
| **1024D coarse hidden** | **8.91** | **14.48** | **9.35** | **8/8** |
| **1024D fine hidden** | **8.89** | **14.48** | **9.39** | **8/8** |
| 1024D final recurrent carry | 12.27 | 13.08 | 13.13 | 6/8 |
| 64-cell native lexical output | 9.81 | 10.41 | 9.56 | 7/8 |
| 1024D static token embeddings | 106.46 | 106.46 | 106.46 | **0/8 (exact equality)** |

This is concrete evidence that **contextual native representations differ with token order**, whereas the original static embedding point cloud is exactly unchanged by token shuffles. The same direction of TwoNN change is seen on both the first four and last four books for writer/query/coarse/fine. The 16-token block shuffle often stays close to original prose, pointing to an important contribution from **short-range word/subword continuity**. That is a plausible explanation, not an established linguistic interaction scale.

**Cross-coordinate control:** Independently permuting each writer-key coordinate across positions gives median TwoNN ≈31.87 vs ≈8.93 for original ordered writer keys (and MST exponent ≈0.981 vs ≈0.926). This demonstrates dependence between frozen geometric coordinates under the chosen finite sample; it does **not** by itself establish fractal topology or grammar.

## Independent MST and correlation measurement check

Per-book MST α=1 log-energy exponents (medians across eight books) are:

| Representation | Original | Token shuffled | Block16 shuffled | Ordered MST dimension accepted on |
|---|---:|---:|---:|---|
| Writer key 64D | 0.9255 | 0.9354 | 0.9226 | **2/8 documents** |
| Reader query 64D | 0.9121 | 0.9340 | 0.9307 | 5/8 |
| Coarse hidden 1024D | 0.9318 | 0.9296 | 0.9375 | **2/8** |
| Fine hidden 1024D | 0.9239 | 0.9273 | 0.9244 | 4/8 |
| Native lexical coarse64 | 0.8821 | 0.8762 | 0.8825 | 8/8 |
| Static embedding 1024D | **1.016** | **1.016** | **1.016** | **0/8, invalid** |

The original AR-018 pilot's 852-key MST-derived dimension ~5.28 is **not robust to the change in sampled population**: these longer natural-prose streams have substantially different slopes. This is exactly why we expanded the study. We should preserve the pilot and new evidence side by side, rather than claim either number as a fundamental constant.

## Original source, evidence and replays

- Frozen model SHA256 **672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e**, tokenizer SHA256 **a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377**, preserved on Wick. No new native weights, code or serving artifacts promoted.
- Original eight Gutenberg source URLs plus SHA256, original encoded 256-token variants and excerpt SHA in **evidence/corpus-manifest.json**, SHA256 **a2415cbc458f487f3aa7be4a3875cbc26bdb8efb3d84b679f2615946bb5bc43d**. Full Gutenberg books are *not* committed, only their source hashes and original token IDs.
- Original native complete 6,144-state JSONL gzip byte stream SHA256 **2f3eb3f271a2ebf0b8cc7d43efd5cafc11625a06d4141ed81535f243092335ec**, split losslessly across eight gzip books in **evidence/trace-parts**. The original full gzip is reconstructed byte-identically by **split_trace.py join**; split and join are archived in evidence/split-receipt.jsonl. Every part is below 50 MiB.
- Offline Rust metrology **196 metric records** (8 books×3 conditions×8 representation/control sets +4 synthetic controls), SHA256 **3a2ae3a3e9113f8f5696fe153a161a5c4449d35687075851ce04023318cc1ded**. Full per-document four-seed MST runs, independent TwoNN/correlation diagnostics and temporal lag ratios are in evidence/metrology-native.jsonl, with per-book summaries in evidence/summary.json.
- A separately coded Python saved-only verifier **PASS** with **6,144 writer-lag checks**, **43,008 vector dimension checks**, 8 exact source/selected-window content hashes and token-sequence shuffles, full static-embedding invariance under all three conditions, and independent **Kruskal n=16 MST** and **TwoNN source-key original-versus-shuffled** checks. It does not reload model weights, independently recompute all 196 Rust metrology point clouds, or serve as external adversarial reviewer signoff.
- Actual original library **139/139** tests and native production build without research features PASS, research Rust harness and synthetic geometry tests PASS. Original Git branch remains isolated from main, no S21 TEST access.

## Decision: what to explore next

**AR-018b passes the bounded order-sensitive geometry observation gate, but does not pass a statistical or generative fractality hypothesis.** There is a repeatable low-sample TwoNN difference between natural and fully token-shuffled sequences, especially in writer/query geometry. But the similar result under 16-token block shuffling, inconsistent MST/correlation dimensions, and short-lag dynamics show that the evidence may be **local sequence texture**, not hierarchical composition across linguistic scales.

**Recommended next AR-019a (not executed here):** A *scale-resolved causal structure falsifier*, using varied block lengths 2/4/8/16/32/64 and independent sentence-/paragraph-order controls on longer documents, plus matching the actual source geometry and next-BPE performance. Require a feature that persists under local-order-preserving but long-range-disrupting shuffles before concluding that recursive observer states add information beyond local causal dynamics. Only then prototype original-native multiscale quaternion observer composition, with AR-017's actual next-BPE credit, correct reciprocal actor-source selection, actual correct BPE generation and ordinary4/16 nondegradation as promotion gates.

No independent fresh-context mathematical review or CI approval has been completed in this authoring session. Keep this unit as a stacked dependent draft research PR, with no protected main merge.
