# NCQ-001S.58 | Physically fixed source keys reveal heldout first-fact preference

**Disposition: Completed preregistered native Mac experiment, independent audit PASS. Physical source-key measurement integrity PASS; true heldout second-fact answers and reciprocal semantic binding FAIL. No checkpoint, optimizer, or serving change promoted.**

## Original provenance

- Research branch ncq/001s58-fixed-key-geometry-20261203, based on S57 head 82becf2c9. S58 protocol committed first, d25384094, **before executable implementation**; standalone Rust native harness committed second, 6205dce0a, **before executing original checkpoint**. Prior scientific receipts unchanged.
- Exactly **one** original native release execution on authorized Mac, exit0 in **430.20 seconds**, producing **1,591 immutable JSONL records**, original receipt SHA256 **edd03b2b56c8ba522ba86fbb02da53624df7043f12e03ba425d282ad253668e6**. Independent read-only auditor PASS, summary SHA256 **b39404924dccad529aa9cd0823c33efd141db3d5f64ba22fe6e4a87a192e5f10**. Native library **139/139** tests and S58 harness **2/2** tests PASS before original experiment.
- Frozen original UORBFY04 SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e; tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377, verified both originally and independently. Original **S21 TEST unopened**. No production native butterfly/AdamW/sparsemax/top8/serving changes, no actor semantic parsing, source-address training, output-time gold reranking, transformer, softmax or model checkpoint promotion.
- Stage counts: 1 input, 1 gradient, 4 actual trained native models, **352 original readout**, **352 original all64 coarse-margin**, **352 physical_source**, **352 original native query_path**, **176 physically fixed query_pair**, 1 integrity. Independent auditor validates all exact native original coarse/fine/total NTP parity, real prepared-greedy equality, original 64-cell Q15 score mixture, causal memory writer provenance, original physical KV key and query Q64 SHA256, production integer key scores, actual sparsemax source weights and all pair-level fixed-physical margins and midpoint score calculations. Auditor does not independently reconstruct full native butterfly BPTT or claim statistical generalization.

## S57 attribution confound resolved with fixed physical source keys

Historical S25 actor/value pairs in this experimental series were already part of earlier project research. S58 **TRAIN identities articles 0,2,3** for 24 original correct-next-token BPE prompts spanning all source orders, both queried sides and value swaps. **STRICT gradient-heldout articles 1,4,5** 24 prompts / 12 two-sided episodes, extra article6 eight prompts, lexically rephrased heldout articles1,4,5,6 32 prompts. Four original S44 ordinary-text and 16 expanded S55 ordinary-text heldout next-BPE examples never enter any gradient. Four predetermined S51 ordinary calibration TRAIN sentences supply only original fine-readout gradient. These are identity-disjoint from THIS frozen gradient, not pristine unseen identities over the project's history. S21 TEST remains sealed.

For each of the 88 evaluation contexts in each original native trained arm, the research-only recorder identifies the two **actual physical source-value KV memory entries** by their original writer steps, with physical K_first and K_second kept in their real first-presented and second-presented order regardless of actor query. The original native production query Q64 is scored against both exact original key64 vectors using the unchanged integer native KV score.

M_actor = score(Q_actor, K_first) - score(Q_actor, K_second).

For 176 same-passage paired actor queries across the four original native arms, both **physical source key64 arrays, their token IDs, writer steps and source entry indices are byte-identical across actor-query swaps**, independently checked. The original Kfirst-minus-Ksecond source score convention NEVER changes gold/rival labels. Original native sparsemax, source copy vote, top8/rank and actual greedy next BPE are recorded separately. The research-only midpoint source query scores and dot product of query difference with key difference are independently recomputed. None is an original serving-time source intervention.

### Real physical source preference switches across two actor queries

| Model after 128 native AdamW steps | Source TRAIN12 pairs | STRICT heldout12 pairs | Extra identity4 pairs | Rephrased heldout16 pairs |
|---|---:|---:|---:|---:|
| Matched zero | **0** | **0** | **0** | **0** |
| Balanced original source WQWK credit | **0** | **0** | **0** | **0** |
| Second-fact original WQWK credit | **3** | **0** | **0** | **0** |
| Second source + native coarse/fine + ordinary | **3** | **0** | **0** | **0** |

For the entire zero and balanced arm, the physical first source wins under BOTH actor queries for **44/44 pairs per arm**. The native query changes and its physical key-score margins move, but never change preferred physical source. Second-focused original next-token training produces three genuine original physical score winner switches only on already-trained passages: article0 reverse=true swap=false; article0 reverse=true swap=true; article3 reverse=true swap=false. Physical first-minus-second source scores across actor0/actor1 queries on these pairs are respectively **-4026 / +12085**, **-11668 / +3497**, and **+1629 / -6169**. These are genuine physically fixed-source-margin sign reversals. They persist in both second-only and second-plus-readout arms, because trained readout parameters do not change original source WQWK keys and queries.

In STRICT gradient-heldout actor pairs, the physical first source remains top among the two physical source keys **12/12 under actor0 and 12/12 under actor1** in all four arms. It remains first 4/4 extra-identity and 16/16 rephrased pairs under BOTH queries. Under second-only training, median physical first-minus-second margins for strict heldout actor0/actor1 queries are **+37822.5 / +34632.5**, versus balanced source **+51384.5 / +48213.5**. They vary with actor query but remain substantially positive. The Qmid native source score also prefers physical first for every strict heldout pair. Therefore the original native geometry **can learn a physical source preference switch within training**, but **does not generalize this physical source election to heldout actors**.

## Four actual native original next-token learning controls

All original models start with exactly the same byte-identical frozen checkpoint and fresh original native AdamW moments. Original optimizer **128 full steps each**, lr_q8=512, wd_shift20, eps16, seed58, sparse_skip and learn_pkm_keys true. Original next-token credit only: S36 copy_only native WQWK first/second-presented group gradients divided by6; balanced mean divided by2; default original source24 coarse/fine gradients divided by12; four separate ordinary calibration fine-readout gradients divided by4 then quarter mixed. No source-address supervision, source-selected actor rules or alternate inference operator.

Four fixed original native arms: zero; balanced_source; second_source; second_plus_readout_ordinary.

| Original full native step128 NTP | Source TRAIN24 | STRICT heldout24 | Rephrased heldout32 | Ordinary original4 | Ordinary expanded16 |
|---|---:|---:|---:|---:|---:|
| Zero | 49,554,555 | 50,515,861 | 66,782,231 | **5,233,691** | **25,250,310** |
| Balanced source | 29,370,908 | **33,984,191** | 44,937,518 | 5,235,452 | 25,249,917 |
| Second-only source | 28,486,966 | 34,417,800 | 46,132,320 | 5,234,857 | 25,249,773 |
| **Second + original coarse/fine/ordinary** | **14,949,380** | **32,635,496** | **42,583,795** | **5,223,298** | **25,053,983** |

The combined original native arm genuinely improves strict-heldout full NTP by **1,348,695** versus balanced and rephrased full NTP by **2,353,723**, and preserves both original4 and expanded16 unrelated-text controls by **10,393** and **196,327** NTP units versus matched zero. These are ordinary next-token probabilities/loss metrics in original integer hierarchy, not correct generated second-fact answers. Second-only source arm regresses original ordinary4 by +1,166 versus zero and so FAILS the ordinary preservation gate even though expanded16 is slightly lower.

### Real generated answers and reciprocal binding

| STRICT gradient-heldout24 original native outputs | Zero | Balanced | Second-only | **Second + readout** |
|---|---:|---:|---:|---:|
| Positive correct first-fact source sparsemax /12 | 0 | **12** | **12** | **12** |
| Positive correct second-fact source sparsemax /12 | 0 | 1 | **4** | **4** |
| Correct first-fact greedy next BPE /12 | 0 | 3 | 2 | **6** |
| **Correct second-fact greedy next BPE /12** | 0 | **0** | **0** | **0** |
| **Complete reciprocal correct-answer episodes /12** | 0 | 0 | 0 | **0** |

Second-source trained original models have **4/12 strictly positive correct-second-source weights** even while the physical first source remains the higher-scoring physical candidate in **12/12** same-passage strict pairs: sparsemax can support multiple KV entries. Neither second-only nor combined trained model answers even one strict heldout second-fact next token correctly. Combined source+readout achieves original source TRAIN24 first-fact **9/12** and second-fact **3/12** correct greedy answers with **one complete two-sided reciprocal episode on TRAIN only**, none STRICT or rephrased. Thus physical source preference switching and correct reciprocal output are local to previously trained identities, not heldout generalization.

## Predeclared gates and scientific conclusion

- Original frozen model/tokenizer SHA and S21 TEST seal, preregistration before pinned code before one Mac original run, native library139/harness2 tests, full 352 original real prediction readouts and 176 physically fixed source-key pair scores independently audited: **INTEGRITY PASS**.
- Fixed physically identical source key64s and writer steps across paired queries, production exact original integer key scores and midpoint scores, first/second physical source winner comparison: **DIAGNOSTIC ATTRIBUTION PASS**, **3 TRAIN physical source switches but 0 heldout physical switches**.
- At least one correct STRICT heldout second-fact greedy BPE: **FAIL, 0/12**.
- Three complete STRICT original and three STRICT rephrased reciprocal two-sided episodes across at least two actor identities: **FAIL, 0/12 each**.
- Source TRAIN NTP improving zero, STRICT and lexical NTP no worse than balanced, ordinary4 and ordinary16 independent nondegradation: **PASS for second+readout+ordinary**, **FAIL original4 for second-only**.
- **FULL QUALIFIED SEMANTIC LANGUAGE LEARNING FAIL.** No model, optimizer or production source-election rule promoted.

**Scientific interpretation:** the original integer query geometry retains actor identity, and original next-token training can alter the relative scores of physical source keys. But on every gradient-heldout pair, the score change is too weak or directionally unsuitable to overcome the persistent first-key preference. Lower full next-token loss and positive correct-second-source sparsemax do not imply physical winner switching or correct second-fact output.

**Next S59 recommendation (not performed):** study original physically fixed query-key scoring of source-position/writer differences, key norms and raw dot contributions under source-order swaps. Preregister a *source-position-neutral, target-blind, native integer geometric score diagnostic* and a separate original-next-token-derived learnable query-key relation hypothesis, without hardcoded actor retrieval, gold-source label, runtime forced second-key selection, transformer/softmax or opening S21 TEST. Require actual correctly generated strict heldout second-fact answers and reciprocal episodes plus both ordinary4/ordinary16 language controls. Avoid further unqualified scalar gradient tweaking.
