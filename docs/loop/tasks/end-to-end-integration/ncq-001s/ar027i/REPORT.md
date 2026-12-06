# AR-027i: Native top-k score-gap and sparsity-threshold diagnosis

**Disposition: first observed native selection threshold fully verified, but semantic promotion FAILS.** Both original release-mode, true next-BPE read-only diagnostic runs exited zero. Each emitted 100 native JSONL records on Wick. Frozen original UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and frozen original ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 were verified immediately before execution. All 24 TRAIN questions from articles 0, 2 and 3, both actor sides/orders/swaps. Strict articles 1,4,5 and sealed S21 TEST were not used for optimization. No training or inference operation was changed.

## Exact frozen hypothesis and original integer derivation

AR027h established that all 24 gradient-active ring7 groups had one positive sparsemax source (k=1), and ring1 had five groups with at least two competing sources. AR027i measures the original exact cached top-two scores and causal memory key writer positions at those very native backward steps, distinguishing top-k candidates from positive sparsemax support.

With descending original Q/K scores z0 >= z1, the original integer sparsemax's second-positive-source criterion is 32768 + z1 > z0. Equivalently, its positive support has k >= 2 iff the top-two gap is STRICTLY LESS than 32768, provided at least two candidates are visible. This is not a learned parameter or a new sparsity rule. All exact 48 score-gap inequalities, native selected weights, support sizes and writer-lag positions pass the saved-only independent audit.

## Actual native measurements

| Geometry | Gradient-active top-k with 2+ candidates | Support >=2 | Support=1 | Minimum score gap | Median gap | Maximum gap | Nonzero centered dz |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ring1 | 24/24 | 5/24 | 19/24 | 17,197 | 64,508.5 | 103,064 | 10 |
| ring7 | 24/24 | 0/24 | 24/24 | 48,393 | 72,074.5 | 109,842 | 0 |

Every recorded training-active step in BOTH ring1 and ring7 has exactly eight top-k candidates, with 31 to 34 original visible memory entries. Ring7 has 24/24 top-two gaps above or equal to 32768, hence 24/24 singleton positive support and zero original WQ/WK score-gradient signal. Ring1 has exactly five top-two gaps below 32768, exactly five multi-source positive-support groups and ten nonzero centered dz entries. The original forward top-k has NOT collapsed to one candidate; native sparsemax positive support has. This corrects ambiguity in earlier descriptions of the selected-memory bottleneck.

Paired ring7 minus ring1 score gap: median difference 13,907.5 integer units; ring7 gap is larger in 17/24 matched configurations. The winning top-scoring physical key writer step is 3 in ALL 48 paired observations; the runner-up writer step changes in 21/24 comparisons. The original sequence prefix is pinned to four fixed role-protocol token IDs [0,55,2728,28], so the winning key was generated at a protocol-prefix position rather than at the actor-value source token. Its associated stored memory value has step 4 due to the original required one-step key lag. Do not conflate key-writer step with associated value step. The original semantic strict evaluation alone decides whether source addresses are correct; no source index is used as a training label.

## Reproducibility, receipts and limitations

Frozen procedure: ORDER.md, recorded before this diagnostic run. Compiler was the original native R4 vector crate through the AR027d research harness, optimized offline Cargo release, fast secondary NVMe build and TMPDIR, no rented GPU. SHA256 original ring1 native 100-record JSONL: 1ea28c763ed159b35dbecb2a2f5f43de207d1b1bab6846022b10ca72aff72168. SHA256 original ring7 native 100-record JSONL: 37f68249c2643771e3bd48d31d4a6569024cc7979e0cdbca732862400e64ea99. Raw JSONL/stderr/checksum copies were checked against mirrored Plexpool byte for byte. The executable and frozen-input hashes are in evidence/build-and-inputs.sha256. Audit's saved-only exact score/support/causality checks and all 48 selected group records are in evidence/native-scoregap-audit.json; the auditor does NOT reimplement original native BPTT or the entire model forward.

The fixed ring7 geometry widens many relative physical Q/K gaps sufficiently that no second memory receives positive sparsemax weight at an original supervised-credit-active step. This is an observed score-scale/sparsity-threshold interaction, not yet evidence that integer score normalization improves source identity. The unchanging winning protocol-prefix key is consistent with prior failures of reciprocal actor-value binding. A mere support increase may include more incorrect sources, so cannot count as learned relational intelligence.

**Next falsifier:** Read-only counterfactual score rescaling, using exact cached original score values and bounded integer shifts, and recording which true source writer keys would enter positive support. Only a subsequent isolated, preregistered native training trial may implement new forward behavior. Preserve unchanged acceptance gates: >=2/12 reciprocal physical pairs, >=1 correct second-presented BPE, >=1 fully generated reciprocal episode, and no ordinary4 next-BPE loss degradation. No model promoted, no S21 TEST read, no source-address oracle.
