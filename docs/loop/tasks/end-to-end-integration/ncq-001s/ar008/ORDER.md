# AR-008 ORDER | Context-conditioned native prediction gradient geometry

**Prerequisite order before first frozen model execution.** AR-007 pivot preregistered this unit; parent is AR-007 commit `c7fc56242379f848ffcd5c54b4740822c5c18ee6`. Isolated branch `ncq/ar008-predictive-gradient-frame-20261204`, stacked behind draft PR #4467; canonical main and other labs untouched. No model changes or optimization.

## Exact inputs and boundary

Original frozen UORBFY04 SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; original ByteBPE tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Use only historical S.59 TRAIN actor articles 0,2,3, for 3 articles × 2 value swaps × 2 fact source orders × 2 actor questions = **24** original masked next-BPE prediction-only examples. S.59 historical strict actor articles1,4,5, extra6 and sealed S.21 TEST remain entirely out of this gradient experiment, so no erosion of the declared strict-gradient-heldout split. Do not read private reserved TEST or fit an oracle actor/source address.

## Four matched gradient contrasts, separately WQ and WK

At one frozen model state independently compute the **real native** `PredictionCreditMode::CopyOnly` gradient for the final true next-BPE on each of the 24 original TRAIN examples. Gradient derives from full original sequence BPTT, not from a source identity, physical position label or direct gold memory address. Flatten only original `KvReadGrad.wq` and `.wk` shears and diagonal in stable [input shears, diagonal, output shears] order. Record all signed original 64-bit gradient coordinates in original JSONL so a separate Rust auditor can independently reconstruct every signed inner product; do not train, edit, or serialize new weights.

For article `a`, value assignment `s`, source order `r`, queried actor `j`, preregister pair sets of **12 each**, always using original same article:

1. **R (relation preserved / order changed):** `(a,s,false,j)` vs `(a,s,true,j)`. Same queried actor and correct next BPE, but actor/source physical order and all preceding context change.
2. **Q (same passage / actor and target changed):** `(a,s,r,0)` vs `(a,s,r,1)`. Physical passage and source keys identical; requested actor and correct answer differ.
3. **V (same actor / value assignment changed):** `(a,false,r,j)` vs `(a,true,r,j)`. Same actor, relative source order and target actor position; next BPE differs.
4. **T (same target BPE / actor and value assignment changed):** `(a,false,r,0)` vs `(a,true,r,1)` and its complementary case for each original article/order, totaling **12**. The same target BPE is assigned to another actor and another physical fact slot.

Report exact signed `WQ` and `WK` dot products, squared norms, offline cosine, fraction of pairs with same sign, medians/means and `R−Q`, `R−T`, `R−V` contrasts where meaningful. Record gradient component nonzero counts, total absolute sums and one-way copy-only original next-BPE loss. Additionally form original physical-first and physical-second 12-row **aggregate** gradients separately for WQ and WK and report their exact signed cosine and common-versus-contrast norm ratio. The S.59 combined aggregate cosine around 0.976 is *background*, not AR-008's new result.

## Interpretation rules

Cosine similarity is **parameter-gradient agreement**, not isometry of model semantic state and not a guarantee that one update helps reciprocal source election. Pair families necessarily differ in lexical target and preceding actor language except for the defined invariances; this is a diagnostic factorial contrast, not a fully unconfounded causal decomposition. WQ and WK are distinct parameter spaces and must not be naively dotted against each other as if they shared a common geometric coordinate frame. Their within-space parallelism and opposite-source aggregate cosine are lawful comparisons. Use signed original integer arithmetic for score products and offline float normalization for report only.

**Falsifiable decision:** If R gradients are distinctly less aligned than a physically similar wrong-relation or lexical-target-preserving comparator, and first/second aggregate directions are largely parallel in both WQ and WK, prioritize analysis of nuisance/lexical credit and an actor-agnostic context-equivariant relation representation, not another WQ/WK dose. If R is distinctly more aligned, test the native pathway between geometric credit and source/cursor/greedy selection next. If inconclusive, stop local sweeps and escalate whole-system geometric binding synthesis and independent critical review.

## Preservation and stop

Exact model/tokenizer input seals; no update, no change to production, no checkpoint saved. 24 original CPU native gradients with per-row original next-token loss and independently audited saved signed WQ/WK arrays. Require a separate Rust audit reading *only evidence* (no model or tokenizer), original pair counts exactly 12 each and verified results, original two pure math tests, native crate 139 tests and no-research production build. One frozen run only; no need for a second costly BPTT run because the raw gradient vectors and exact crossproducts are independently verifiable; if confidence requires a deterministic replay, limit it to one explicitly designated input and compare exact signed coordinate SHA. Preserve S.21 seal, historical gradients split and other labs. Publish negative-first REPORT, PICKUP, notebook, dependent draft PR and independent review request, no merge or model promotion.
