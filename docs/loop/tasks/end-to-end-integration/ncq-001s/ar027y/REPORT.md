# AR-027y: Original native protocol-prefix versus actor-source geometric Q/K scores

**Disposition: frozen original native Q64/K64 attribution PASS, independently reaudited; semantic source binding remains FAIL. No model promoted.** Original UORBFY04 SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e, ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Original TRAIN articles 0/2/3 only, 24 Q/K native actor questions and full separate 288 lexical TRAIN actor queries per ring1/ring7. Strict articles1/4/5 and sealed S21 TEST unopened. This is actual previously executed native Rust vector evidence, revalidated and decomposed without new optimizer or inference changes.

## Verified native geometry

The original native score is clamp_i32((sum of 64 integer Q[d]*K[d] plus 2^17) right-shift18). Exact independent native vector score recomputation matched original AR027l Rust results for protocol writer key step3 and both original actor-value writer keys; all original causal one-step source positions checked. Observed original protocol-versus-actor signed coordinate contributions, magnitude and cancellation, vector norms and cosines are analytic diagnostics, not a new scoring operator.

| Original 24 TRAIN questions | Ring1 | Ring7 |
| --- | ---: | ---: |
| Protocol key beats BOTH actor keys | **24/24** | **24/24** |
| Queried actor key beats other actor key | 12/24 | 12/24 |
| Reciprocal queried actor key preference for BOTH questions in same passage | **0/12** | **0/12** |
| Median protocol-minus-queried-actor native score | **+108,285** | **+128,439.5** |
| Median norm ratio protocol K / queried actor K | **0.9305** | **0.9389** |
| Median query cosine protocol key | **+0.4539** | **+0.4593** |
| Median query cosine requested actor key | **+0.1949** | **+0.1564** |
| Cases cosine(query,protocol) greater than cosine(query,requested actor) | **24/24** | **24/24** |
| Median top-eight abs coordinate share protocol-actor raw score difference | 50.0% | 51.2% |
| Median signed cancellation fraction in protocol-actor raw score difference | 67.3% | 62.5% |
| Median cosine(Query0-Query1, ActorKey0-ActorKey1) | +0.04737 | +0.08139 |

**Geometric inference:** The original protocol key has a SMALLER norm than the requested actor key on median, yet dominates because the query has much stronger angular alignment to the protocol key. The fixed prefix cannot be blamed on key magnitude alone. The very weak query-difference versus actor-key-difference cosine and zero reciprocal actor-source preferences establish an additional actor-discrimination problem independent of protocol-prefix dominance. This does not prove why training produced the alignment nor that normalizing or suppressing the protocol direction would fix retrieval.

Per article block, protocol beats both actor keys 8/8 each. Ring1 median protocol minus true actor score gap by article0/2/3: +166,703 / +101,896 / +78,812.5. Ring7: +141,784.5 / +128,118 / +120,695.5. Actor-only ranking correctly follows the asked actor in exactly 4/8 each article.

## Crossed TRAIN lexical evidence and limitations

AR027t independently recorded 576 original BPE-gradient receipts per ring including complete Q64 and actor K64, with original BPE correct/wrong same-input controls. All exact original 64D native actor scores reproduce. In the 288 unique lexical prompts per topology, the asked actor's key wins over the other actor's key in **140/288**, median score margin −2,502 ring1 and −6,407 ring7. Binary actor-name, value-name, fact-order, assignment-swap and actor-side groups each yield 70/144 correct actor-only direction for both levels of each factor. Actor-pair article0/2/3 contributes ring1 48/96,48/96,44/96; ring7 the same. These counts alone do not establish semantic generalization.

**Critical scope:** The full 288-prompt AR027t lexical receipt lacks the physical protocol K64. We therefore DO NOT infer protocol dominance for that expanded lexical matrix. The prefix dominance observation is strictly from original AR027l's 24 native actor questions. Source writer identities are POSTHOC grading labels only and were not sent to any original model gradient or runtime source-election operator.

## Exact evidence and proof boundary

Preregistered ORDER.md committed to GitHub before this new independent numerical analysis. Original AR027l 27-row and AR027t 579-row native Rust logs for each ring topology were reverified by original SHA256 receipts and compared byte-identically to Plexpool mirrors. Independent saved-only audit.py independently reconstructs each original 64D i64 QK integer score including Q18 round/clamp, all 64 coordinate products, original causal protocol and actor writer positions, physical key identity between paired actor questions, and the full original TRAIN lexical factor/target census. PASS and byte-identical rerun. Full detailed result resides on Wick NVMe at run-logs/ar027y-native-geometry-audit.json, mirrored byte-identically to Plexpool; compact summary and per-case coordinate metadata in evidence/. Auditor does not replay native R4 forward/BPTT and the original model has not been changed.

## Next research falsifier

AR027z should test whether a *source-independent* projection away from the frozen protocol-key direction reduces the prefix over-alignment, without a gold actor-source oracle and without changing the runtime. Apply a read-only posthoc projected Q64 scoring comparison alongside a random-direction control on these original native Q/K vectors; require improved reciprocal actor-source key choice, not merely lower protocol scores. A subsequent opt-in original next-BPE-trained geometric operator would still require strict reciprocal physical source election, true second-presented greedy BPE, generated reciprocal episodes and ordinary4 nondegradation before promotion. No unsupported claim of a completed geometric language model.
