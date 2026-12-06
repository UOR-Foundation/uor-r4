# AR-027t: original native complete lexical actor/value gradient attribution

**Scientific disposition:** Both full native ring1 and ring7 factorial gradient experiments completed. Independent integer-vector, source-key, TRAIN lexical roster, factorial and negative-control audits PASS. **NO successful reciprocal geometric source binding, new trained checkpoint, or model promotion.**

## Experiment and original control boundaries

UOR-R4 original frozen UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e, original ByteBPE tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Actual optimized original integer-geometric native runtime executed on Wick. TRAIN-only lexical pools from original articles 0,2,3; no strict article1/4/5 gradient labels, no S21 TEST. The complete original AR027s validated lexical factorial crosses 3 actor-name pairs x 3 value-token pairs x actor-name flip x value-name flip x fact order x value assignment x asked actor side = **288 unique original TRAIN prompts per topology**. Each has actual correct and deliberately wrong other-actor original next-BPE target, giving **576 real masked original native BPTT calls per topology and 1,152 across both**. Each optimized native run exited 0 and generated 579 JSONL records.

Original role-protocol token prefix and single-token targets remain frozen. Actual physical source values U live in 1024D model space and causal writer keys K and query Q live in 64D key space. Native training loss gradients alone generated the observed original supervised 1024D dr; physical actor writer addresses were consulted ONLY by the posthoc analysis of separately preserved original prepared forward memory. They are never native optimizer targets, never used for source selection, and do not change gradients. The native model, NTP loss, sparsemax, top-k, Q/K, copy/read path and checkpoint remain unchanged.

## Essential gradient sign convention

The measured quantity is G = round_shift15(dot(dr,U_queried)) minus round_shift15(dot(dr,U_other)). Here dr is the original native **loss derivative**, not a probability or a downhill optimization direction. Positive G means increasing the queried-actor read weight relative to the other actor would **increase** the loss in the local unconstrained readout derivative, while negative G corresponds to a *counterfactual downhill* direction. The latter cannot actually propagate into a Q/K score update when its source is outside positive sparsemax support. The historical AR027q/r descriptions of positive derivatives as a source that the gradient "favors" should be read as **positive signed derivatives**, not as guaranteed descent-favorable model preferences. Original numerical measurements remain valid; interpreting the sign as learned semantic selection would be incorrect.

The physical geometric ranking is a separate score difference S = clamp_i32(native_signed_roundshift18(dot(Q64,K_queried))) minus clamp_i32(native_signed_roundshift18(dot(Q64,K_other))). The original 64D score rounds and clamps EACH physical key independently before subtraction; rounding the difference once would not be equivalent. No mixing of dr 1024D with K 64D or unearned source-address gradient supervision occurs.

## Actual native factorial results

| True-target TRAIN metric (288 input prompts) | Ring1 | Ring7 |
| --- | ---: | ---: |
| Positive signed original actor-relative readout loss derivative | 152/288 | 152/288 |
| Negative signed derivative: counterfactual downhill actor relative weighting | **136/288** | **136/288** |
| Original forward Q/K geometric score ranks queried actor key above other actor key | 140/288 | 140/288 |
| Correct actor key has original positive sparsemax weight | **20/288** | **0/288** |
| Fixed protocol-prefix key has original positive sparsemax weight | 288/288 | 288/288 |
| Original selected support singleton, killing relative score gradient | **252/288** | **288/288** |
| Original native cases with nonzero centered Q/K score gradients | 36/288 | **0/288** |
| Both actor queries have positive original precenter derivatives (144 same-passage pairs) | 56/144 | 56/144 |
| Both actor queries have counterfactual downhill precenter gradients (same 144 pairs) | **48/144** | **48/144** |
| Total original correct next-BPE TRAIN loss | 589,520,028 | 597,017,144 |
| Total wrong other-actor next-BPE TRAIN loss | 594,792,444 | 596,935,176 |

The wrong-target experiment changes the actual BPE loss and derivative, but cannot alter native forward Q/K selection on identical prompts. In particular, correct-target loss is lower in aggregate than wrong-target in ring1, but slightly higher in ring7. This is original TRAIN-only evidence, not generalization or successful generation.

### Lexical effects on the original positive signed derivative

| TRAIN value pair, across all 3 actor-name pairs | Positive original derivative | Negative (counterfactual downhill actor) |
| --- | ---: | ---: |
| Article0 values: arrow / balloon | **0/96** | **96/96** |
| Article2 values: beach / bicycle | 56/96 | 40/96 |
| Article3 values: bookshelf / branch | **96/96** | **0/96** |

The same 288 true-target factorial configurations are explicitly paired with an otherwise identical intervention changing exactly one of the named factors. **Signed derivative reversals (out of 288 matched directional comparisons per factor):** deliberately switching correct to wrong original BPE target 208; lexical actor-name pair flip 16; lexical value-token pair flip 80; fact presentation order flip 16; value-to-actor assignment swap 80. Because each symmetric binary-flip comparison is counted from both endpoints, those rates describe cell-level sensitivity, not 288 independent statistical trials. There are only 3 TRAIN actor and 3 TRAIN value pairs; do not claim population significance.

**Direct physical-value identity check:** for each fixed value pair, lexical value flip and value-to-actor assignment, all 24 actor-name/fact-order/actor-question combinations produce the **exact same original physical U1024 value tensor for actor0 and actor1** (one unique tensor per position). Their contextual writer-key K64 tensors, by contrast, have 12 distinct values per actor position. This exact native result holds for both ring1 and ring7. In the tested architecture, the stored readout value carries lexical token identity, while actor/context differentiation must be expressed elsewhere, including the writer keys and query. Yet original Q/K source election fails to select reciprocal actor sources and the correct actor's key is rarely in positive support.

**Cross-topology clarification:** each of the 576 matched original BPTT records has the same positive/negative actor-relative derivative sign in ring1 and ring7. Exact unrounded 1024D actor-value derivative differences match in 504/576 records; rounded Q15 differences match in 532/576. Original 64D actor Q/K geometric margins differ in **all 576** matched records. Equal discrete signs do not imply identical geometry or gradient magnitude.

## Reproducibility and integrity

Original full preregistration ORDER.md was committed to GitHub before new native BPTT execution. Native optimized-release Cargo build passed on Wick using offline local dependencies. All two original full gradient runs exited successfully with 579 JSONL records each and 576 original correctly/wrongly supervised native BPTT results. Original SHA256 input hashes and compiled binary/source receipts are in evidence/native-source-inputs.sha256. The original binary emits research-only full supervised dr as a copied trace field, without changing any native loss/forward/backward arithmetic or any optimizer.

Independent saved-only audit.py recomputes the original full 1024D signed native dr dot both original actor-value tensors and native Q15 rounding, actual full 64D native Q/K scores and native Q18 rounding/clipping, causal physical writer-step lag, original source/target identity and same-input correct/wrong forward invariance. The auditor validates all 288 x2 lexical cells per topology, exact original AR027s prompt hashes, original BPE target IDs, writer positions and ring1 original physical source scores, independent original AR027s roster SHA256, per-article/lexical factor sign effects, and cross-topology per-cell numeric differences. **Audit PASS and byte-identical rerun.** Its complete per-cell detail resides at Wick /mnt/nvme2tb/r4-research/run-logs/ar027t-independent-audit.json and a byte-identical mirrored Plexpool copy. GitHub contains the compact summary evidence/factorial-summary.json and the complete 1,152-cell evidence/all-native-factorial-cells.csv. Full native raw JSONL/stderr/checksums are mirrored byte-identically on Plexpool; each passed SHA256 verification. The auditor does not independently replay native model inference or BPTT.

No model checkpoint was trained, saved or promoted, no original strict article gradient data or sealed S21 TEST was opened, and no rented GPU resources were used.

## Scientific conclusion and next falsifier

**Two distinct failures are supported by native evidence, not a generic lack of training compute.** First, the original readout/value-gradient direction depends much more on lexical value-token identity than on actor-name identity in the tested crossed roster, often with the *opposite* actor-dependent signed loss derivative. Second, the actual geometric source selection is dominated by the fixed protocol-prefix key and usually annihilates differentiated original score gradients. The exact unchanged U1024 value tensor across actor-name permutations is a strong mechanistic clue; the 64D writer-key context variation exists but has not translated into correct actor-specific retrieval.

The next affordable falsifier should inspect alignment between the ORIGINAL token-prediction readout head (coarse/fine BPE) and the original lexical input memory-value U1024 representations. Test whether the original output target gradient is properly dual to its corresponding stored value token before intervening on geometric actor-source selection. Keep source identifiers strictly for grading and use the original next-BPE objective and true generated-BPE/reciprocal physical source/ordinary4 gates for any later opt-in integer-geometric training arm. No claim of frontier reasoning or model completion is warranted here.
