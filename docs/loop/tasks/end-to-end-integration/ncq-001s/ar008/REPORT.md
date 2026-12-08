# AR-008 REPORT | Native next-token gradient follows contextual frame more than preserved actor–answer under source reordering

**Disposition: bounded ORIGINAL NATIVE CPU GRADIENT EXPERIMENT COMPLETE. Original parameter update count = zero; original checkpoint remains bit-identical. Independent signed-gradient audit PASS. The comparison finds a contextual-history gradient-frame sensitivity and a strong common writer-gradient component, but does NOT prove a unique physical-position cause, a broken gradient implementation, or any new relational generation success.**

## Negative findings first

1. **Relation-preserving source reordering does not yield a consistently shared gradient frame.** The same actor and same correct next token, with two source facts reordered (family R), have **median WQ gradient cosine 0.59516** and median WK cosine **0.90359**. In contrast, keeping the same actor, source presentation order and query while *changing which value the actor carries* (family V) produces **median WQ cosine 0.93361** and WK **0.95008**. On every original TRAIN article 0, 2, 3, this V-over-R pattern holds separately for WQ and WK. Thus preserving the semantic actor→value assignment across an order change yields **less** prediction-gradient agreement than preserving the surface question/source order across a changed value assignment. **Caution:** R changes previous discourse, source position and facts' textual order together; V changes answer token and fact-value text but keeps source actor slots fixed. This is a controlled factorial diagnostic, not a unique position-causality attribution.
2. **Source-first vs source-second writer gradients are overwhelmingly common-direction.** Independently formed original `WK` aggregates have cosine **0.976036**; `WQ` aggregates have cosine **0.780278**. Their norm of first-minus-second summed gradients relative to first-plus-second is **0.11156** for WK, versus **0.35828** for WQ. This disaggregates the previous S.59 pooled ≈0.975669 gradient cosine: the writer learns nearly parallel update directions under opposing physical source requests, while reader gradients are relatively more differentiated. They are separate parameter spaces; it is **invalid** to dot WQ and WK parameter gradients directly against each other as if they represented the same geometric state frame.
3. **Matched gradient cosines alone do not establish source correctness.** Under identical source passage but opposite requested actor and correct answer, family Q, median WQ cosine **0.34770**, WK **0.78413**. When the same correct answer token is reassigned to the other actor under a value swap (family T), median WQ cosine **0.34935**, WK **0.74000**. Thus retaining target BPE alone does **not** make the reader gradient agree across different actors. Every one of the 48 paired gradient dots is positive, but positive alignment can still be overwhelmingly nuisance/common direction, not correct source-conditioned credit.
4. **No learning or new generated-answer improvement is claimed.** AR-008 computes 24 real frozen native prediction gradients and source-order/actor/value pair comparisons only. No optimizer step, altered WQ/WK, modified source scorer, next-token generation after update, new blind heldout evaluation or GPU qualification occurs here. Previous AR-007 strict gradient-heldout reciprocal source choices remained 0/12; AR-008 did not re-open those actors or reserved S.21 TEST.

## Exact original model and preregistered population

- Research branch `ncq/ar008-predictive-gradient-frame-20261204` based on AR-007 commit `c7fc56242379f848ffcd5c54b4740822c5c18ee6` (draft PR #4467; stacked predecessors AR-006 #4466, AR-005 #4465, AR-004 #4463, AR-003 #4462, AR-002 #4460, S.59 #4459). Canonical main untouched.
- Frozen UORBFY04 model SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; original ByteBPE tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Both checked on the original Mac research execution, model roundtripped to the same SHA and originals verified on Wick.
- Historical previously exposed S.59 TRAIN actors articles0,2,3 only. `3 articles × 2 source orders × 2 value assignments × 2 queried actors = 24` original masked final-next-BPE examples. The original 24 strict gradient-heldout actors articles1,4,5, extra article6, and reserved S.21 TEST were **not used in any gradient or evaluation**. Accordingly, strict-gradient-heldout split is preserved for future experiments; the 24 TRAIN identities themselves are historical development fixtures, not fresh blind observations.
- At each example, the original `ButterflyV4Model::accumulate_sequence_grad_credit_mode_with_evidence` computes native `PredictionCreditMode::CopyOnly` BPTT using the true **next BPE token only** (`mask.last = 1`) and real original entire input prefix. Only WQ and WK original signed gradient arrays are analyzed; no source-memory entry, gold actor address, physical-slot target or custom comparator enters gradient generation. The original gradients are emitted as signed integer arrays, not estimated or predicted by another model.
- WQ and WK each contain **11,264 original parameter gradient coordinates** per row. There are 24 rows, **48 complete signed vectors**, **540,672 original signed coordinates** preserved in JSONL and independently checked. Cumulative original masked next-BPE training loss is **49,505,138**, consistent with AR-005 and AR-007 original model input.
- All pairwise dot products and squared norms are **signed i128 exact offline diagnostics** over real integer gradient vectors. Cosines are float normalizations solely for offline analysis, never an added runtime operator or serving rule.

## Registered factorial comparisons

Each family has exactly 12 pairs, all within an original article. Cosine 1 denotes identical signed gradient direction, zero denotes orthogonal and negative denotes opposing direction.

| Family | Condition held fixed / changed | Median WQ cosine | Median WK cosine | Mean WQ | Mean WK |
|---|---|---:|---:|---:|---:|
| **R: relation preserved** | Same actor and target; physical fact order reversed | **0.59516** | **0.90359** | 0.60038 | 0.88040 |
| **Q: same passage** | Same facts and source order; asked actor and target changed | 0.34770 | 0.78413 | 0.34242 | 0.77487 |
| **V: same actor and order** | Actor and source order fixed; correct value changed | **0.93361** | **0.95008** | 0.90931 | 0.94876 |
| **T: same answer** | Correct target BPE fixed, actor and its assignment changed | 0.34935 | 0.74000 | 0.34137 | 0.76594 |

The independent auditor recomputes median gradient similarities: **R−Q WQ +0.24746, WK +0.11946; R−V WQ −0.33845, WK −0.04649; R−T WQ +0.24581, WK +0.16359**. These are difference-of-family medians, not same-distribution within-sample causal effects.

### Robustness within each historical training article

| Article | R WQ median | V WQ median | R WK median | V WK median |
|---|---:|---:|---:|---:|
| 0 | 0.67090 | 0.92195 | 0.90853 | 0.92682 |
| 2 | 0.55383 | 0.94765 | 0.90698 | 0.96114 |
| 3 | 0.58897 | 0.89798 | 0.82231 | 0.95581 |

The directional inequality V > R is observed for all **three** separate articles and both projections. Three development articles are not enough for a general population claim; they do rule out one article alone causing the pooled comparison.

### Physical-first versus second aggregated original gradients

| Original gradient space | Cosine(first, second) | Norm(first − second) / norm(first + second) |
|---|---:|---:|
| WQ reader projection | **0.780278** | **0.358280** |
| WK writer projection | **0.976036** | **0.111559** |

Original groups contain 12 actual questions each; the physical-first/second grouping uses actual original source-value writer order, not an optimizer target. The first and second aggregates are exact sums of the 12 original signed gradient vectors, and their norms and dot product are audited independently. The common-direction term in WK has much larger energy relative to the contrast term. This strongly suggests a shared update direction, but it does not establish that the common term is semantically uninformative or that WK must itself become orthogonal between actors.

## Verification

- One original frozen native Apple silicon CPU run, successful exit0. **80 original JSONL records**, **4,643,312 bytes**, SHA256 `960a56711700191639aa70a8e6515c1c3722cd2ecaa4d9a6ad90af4dcadbc4d0`, capturing 1 artifact seal, 24 raw gradient vectors, 48 original matched pair records, four family summaries, two original physical-first/second aggregate arrays and one final summary. No optimizer, no model state modification, no checkpoints.
- Independent Rust-only auditor reads **only the original saved JSONL** (no original model or tokenizer). It validates exactly 24 original TRAIN rows, 540,672 signed original parameters, 96 signed original per-pair dot/norm checks over 48 pair objects, all preregistered 12×4 matched pair identities, raw median/mean cosines, physical source aggregates, total native next-token loss, absence of excluded heldout actors and seal flags. Verdict **PASS**. Audit SHA256 `c09a71c01f46d78a202a28f63b8b434abce07cacbf7010d8296e2e3a0b168d72`.
- After source-only formatting, a frozen **single preregistered row** (article0/swap0/reverse0/actor0) was independently rerun natively, and the input seal and 11,264 WQ plus 11,264 WK original signed gradient values matched the corresponding original JSONL rows **byte-for-byte**, SHA256 `4c77ac9cc48e3e507cfbb542c4dcf79c0b2e3f0f7494fe8edae2e0b513f5cbc3`.
- Two pure native standalone harness tests PASS; native library **139/139** tests PASS; production `uor-r4-native-vector` build without research features PASS. Shared S.59 Cargo target reused without another large compilation cache.
- No trained checkpoint or production serving code modification, no source-address gradient, no reserved S.21 test. The original model and tokenizer remain on Wick and are excluded from committed artifacts.

## Research verdict and continuation

The real gradient differences **track source-order/context changes strongly enough to defeat same-actor/same-answer invariance**, while same actor and source presentation can preserve high parameter-gradient alignment despite a changed answer. WK's physical-first and physical-second original aggregate directions remain unusually close, compared with WQ. This is compatible with **context-dependent writer-frame nuisance and an under-differentiated writer-credit pathway**, not conclusive proof of a single defective gate, key projection, optimizer or backward rule.

**Recommended AR-009:** Stop the local WQ/WK-gradient-dose and gate/key perturbation cycle as required by the AR-007 pivot. Develop a **formal, falsifiable, actor-agnostic geometric relation-transport specification** in which source keys and reader queries live in mutually compatible observer frames under source-order/context transformations. The immediate test should be a small native integer operator-law counterexample/verification suite using existing permitted quaternion rotors and structured transformations, not another trained model. Define an invariant query–key pairing, show which current original V4 operation breaks the claimed equivariance, distinguish exact algebraic invariance from quantization tolerance, and require actual next-BPE-only learning reachability before proposing any trainable implementation. Have an independent reviewer challenge the proposed operator and its leakage/serving constraints before training. Only then consider a bounded candidate using fresh identity transfer, real reciprocal source election, real greedy BPE, ordinary4/16 and reference/fast parity. **AR-009 is not executed here; AR-008 alone does not establish that a particular equivariant design will work.**
