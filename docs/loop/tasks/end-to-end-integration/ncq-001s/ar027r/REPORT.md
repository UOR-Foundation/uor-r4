# AR-027r: Native original actor-query × fact order × value-swap × BPE-target factorial

**Scientific disposition: independent frozen native source-gradient factorial AUDIT PASS; actor-specific relational readout remains insufficient and no model promotion is justified.** This is a saved-receipt-only factorial analysis of AR027q actual optimized native UORBFY04 1,024-dimensional precenter gradient vectors and physical actor-values, not a new training run. Original checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Original TRAIN article IDs 0,2,3 only. No heldout gradient optimization, S21 TEST, source-address teacher, score operation change, checkpoint promotion or GPU rental.

## Design and exact native numerical basis

Three independent article blocks, each fully crossing four 2-level factors: queried actor side (0/1) × passage fact presentation order (normal/reversed) × swapped value assignment (false/true) × original BPE supervision (correct / deliberately wrong other actor). This gives 3×16=48 original native gradient records per ring topology (ring1 and ring7), each trace with actual original 1,024D readout gradient dr and both immutable physical 1,024D actor-value memories, 64D original query Q and actor-source keys K, original positive sparsemax selection and exact BPE next-token objective. All source addresses are grading-only metadata and are not used to alter inference or train.

The primary signed per-example statistic is Y = (round_shift(dot(dr,U_actor0),15) − round_shift(dot(dr,U_actor1),15)) × (1 if side=0 else −1). Y>0 favors the queried actor's memory VALUE in the original loss derivative *before* sparsemax centering. Actual actor-key geometry uses the independent 64D original Q/K score, not dr·K, which would conflate incompatible spaces. The independent Python audit reconstructs all 1,024D and 64D integer dot products, native rounding and clipping, original causal writer positions, 48-factor-cell inventory, correct/wrong target control, immutable source values and keys across a same-passage actor-question change, and exact same-input target-controlled query identity. No BPTT replay or inferred source gradient.

## Native factorial measurements

| Original TRAIN measurement | Ring1 | Ring7 |
| --- | ---: | ---: |
| Correct-BPE original precenter gradients aligned with queried actor | **12/24** | **12/24** |
| Wrong-BPE gradients aligned with queried actor | **12/24** | **12/24** |
| Correct target paired reciprocal actor readout directions | **4/12** | **4/12** |
| Wrong-target flips original actor-relative sign for same input | **16/24** | **16/24** |
| Actual forward original Q/K reciprocal physical actor sources | **0/12** | **0/12** |
| Original correct-target query Q/K preference in right actor direction | 12/24 | 12/24 |
| Original native positive selected actor source (correct-target cases) | 2/24 | 0/24 |

**The variation is concentrated by article block, not a clean general factor main effect.** For each value-swap × fact-order combination, among the six TRAIN queries (three article blocks × two actor sides), exactly 3/6 correct-target gradients have the desired actor-relative sign. This holds for all four such order/swap cells and for both topologies. But all 4/12 correct reciprocal **precenter** actor-pair successes occur in article 3 (4/4 for article 3, 0/4 for article 0 and 0/4 for article 2). Changing correct to deliberately wrong next-BPE target reverses the sign in 8/8 article-0 cases, 0/8 article-2 cases, and 8/8 article-3 cases. These discrete per-article patterns are consistent across topology. The source-value signal has content-specific response, rather than an invariant actor-binding rule.

Balanced native signed mean target factor shift: wrong-minus-correct Y approximately -199.08 integer read_dp units for ring1 and -202.13 for ring7. Across all target conditions, the main effect of order, swap and actor side on signed Y is small relative to this target shift (ring1 order -4.25, swap +0.33, side -5.58; ring7 order -0.96, swap -4.13, side -2.63). **Do not interpret this as proof of target generalization**: a large numeric target effect coexists with only 12/24 correct actor alignment and with zero physical reciprocal forward selections.

**Correction to aggregate claims:** Ring1 and ring7 have identical discrete sign outcomes for all 48 original factorial cells, but the original signed read-gradient difference is NOT perfectly bit-identical across topology. Of 48 paired cells, the full unrounded 1,024D actor-value gradient difference equals between topologies in 38; rounded read dp difference equals in 43; actor-aligned sign is identical in all 48. Original Q/K actor-source score differs in all 48. Earlier equal aggregate counts must not be used as proof that raw gradient vectors were identical. The independent factorial auditor preserves all discrepant cells in evidence/native-factorial-audit.json.

## Limitations and next falsifier

Three TRAIN article blocks are inadequate to infer population behavior or make statistical-significance/generalization claims. Fact-order changes and value swaps change actual passage content, writer positions and potentially memory vectors; they are not pure interventions on an otherwise identical physical source representation. This factorial is a *descriptive controlled-prompt audit*, not an experiment that independently intervenes on semantic actor identity while holding every other input constant.

The data indicate two distinct, empirically observed barriers: (1) original masked next-BPE gradient does not consistently assign precenter value-readout preference to the requested actor, with extreme dependence on which article/value pair is used, and (2) original geometric Q/K source election and positive sparsemax support fail to transmit actor-specific relational credit (0/12 reciprocal selected source pairs). More epochs of the current conditioner or simply widening source support cannot be considered proven remedies. The next economical falsifier should isolate whether the actor-value label and token-embedding geometry drive the direction rather than actor identity, using a larger preregistered training-only roster with lexical identity permutations and heldout articles still sealed. Evaluate real native BPE generation and source election under the unchanged gates before any model promotion.

## Receipts and reproducibility

Source original full native runs: /mnt/nvme2tb/r4-research/run-logs/ar027q-original-precenter-ring1.jsonl and ar027q-original-precenter-ring7.jsonl (51 records each), originally executed and SHA256 verified under AR027q. At AR027r these originals were revalidated by SHA256 against their original .sha256 receipts and byte-compared to mirrored Plexpool original copies. AR027r audit.py independently recomputes all 48 actual original TRAIN gradient-value dot products and Q/K scores for both topologies, validates all 2×2×2×2 factorial cells per article, records individual cells, source identity and control invariants, and emits evidence/native-factorial-audit.json. Its output was rerun byte-identically. This task adds NO changes to native model source, no new model or optimizer, no sealed S21 TEST, and no GPU spending.
