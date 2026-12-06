# AR-027j: Native physical actor-value source ranks versus bounded integer score rescaling

**Disposition: negative for score scaling as a standalone geometric binding repair. No new model training or promotion.** Original UORBFY04 checkpoint and ByteBPE, native R4 prepared inference, original actor-value TRAIN facts, and original integer top-k/sparsemax scoring were retained. Research-only replay measures every visible causal physical memory key and both actor-value source key ranks, with known actor-source addresses used only to grade results. No actor source oracle changed inference or trained parameters.

## Experiment

On Wick, both ring1 and ring7 were run through all 24 original TRAIN cases (articles 0,2,3; both fact orders, actor sides and swaps). Original checkpoint SHA256: 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e. Original ByteBPE SHA256: a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. The optional AR027J_RANK_ONLY research harness reads the original native Q/K scores and computes signed arithmetic shifts by 0, 1 and 2 before the original unchanged kv_top_k and kv_sparsemax. It records physical memory value steps, one-step-lagged key-writer positions, original actor-source raw ranks and top-eight positive support. Native model forward and checkpoint remain unchanged.

A second, stronger native reexecution records **every visible physical memory score**, not just rankings and selected scores. An independent saved-only auditor recomputes the exact score shifts, descending top-k candidate order and tie rules, native integer sparsemax positive support, weights and actor-source ranks from all scores. All recomputed results match the actual native observations.

## Measured outcomes on original TRAIN actor questions

| Outcome across 24 cases | Ring1 | Ring7 |
| --- | ---: | ---: |
| Correct actor-value source in original top8 | 17/24 | 14/24 |
| Correct source positive at original score scale | 2/24 | 0/24 |
| Correct source positive with half-scale scores | 3/24 | 2/24 |
| Correct source positive with quarter-scale scores | **8/24** | **4/24** |
| Wrong actor source positive at quarter-scale | **8/24** | **2/24** |
| Top-scoring key was protocol-prefix writer position 3 | 24/24 | 24/24 |
| Median raw rank among both actor source keys (48 per topology) | 5.5 | 8.0 |

Mean native positive-support size rises from **1.21 to 3.58** in ring1, and **1.00 to 3.75** in ring7, at quarter-scale scoring. The original top-ranked protocol-prefix key remains the winner in all cases, and many true actor-value source keys are outside top8. Arithmetic rescaling without changing ranking cannot recover missing top-eight keys.

**Extra exploratory posthoc comparison, not originally preregistered and not native inference:** Remove the four protocol-prefix writer positions from already computed top-eight source lists. The first remaining winner would be the correct actor-value key in **4/24** ring1 cases and **3/24** ring7 cases, but would favor the wrong actor-value key in 3/24 and 1/24 cases respectively. This is not a promotion candidate or demonstrated source-selection repair.

## Research disposition

The AR027i observation was that ring7's score-gap distribution exceeded the native positive-support threshold 32768 at every backward-credit-active step. AR027j shows why score normalization alone cannot resolve the actual actor-binding failure: the dominant key corresponds to a fixed role-protocol position, while true actor-value sources are often ranked below unrelated memories. Greater sparsemax participation may enlarge the set of incorrect keys and did not create actor-conditioned selection in the frozen source-rank test.

The 24 TRAIN cases are not heldout. Neither rescaling nor prefix exclusion was run as a new trained semantic model, so there is no new heldout next-BPE or reciprocal source-selection result. Previous AR027e variants still fail all semantic promotion gates. Do not claim geometric intelligence from extra positive support or source rank arithmetic. A useful next falsifier is native 64D query discrimination between actor questions, relating the query change to scores of protocol-prefix keys versus the actual two physical actor-value keys, with known source addresses only for grading. Any new training arm needs a separate frozen protocol and strict acceptance criteria.

## Reproduction and verification

Frozen order: ORDER.md, committed before execution. Both strengthened original optimized-release native runs exited 0 and produced 27 JSONL records each. Original checkpoint and tokenizer SHA256 pinned; native input/output log SHA256 checked and byte-identical copies archived on mirrored Plexpool. The independent full-score auditor PASS is evidence/physical-source-audit.json; optional prefix-exclusion arithmetic is evidence/posthoc-prefix-exclusion.json; binary and input digests are evidence/inputs-executable.sha256. Definitive raw receipts are in the Wick fast NVMe run-logs directory as ar027j-native-fullscore-ring1 and ring7 files, and on mirrored Plexpool. The auditor does not reimplement the full native model; it independently reconstructs rank, native top8 and integer sparsemax from all native physical scores. No S21 TEST access, model promotion, GPU rental, source-address training oracle or inference changes.
