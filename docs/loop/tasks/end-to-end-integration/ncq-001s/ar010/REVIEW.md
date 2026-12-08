# AR-010 internal adversarial design-gate review

**Review status:** Executed by the authoring research session against the original repository structures and an independently implemented saved-receipt Rust audit. This is **not** a separate fresh-context reviewer or the required exact-head independent PR review. Findings are recorded openly; a separate independent reviewer must still challenge the proposed learning mechanism before promotion.

| Gate | Determination | Evidence / falsifier |
|---|---|---|
| R1 Exact Q8 relative score | **PASS, algebraic only** | 3,072/3,072 all `f_q,f_k` combinations on 48 authentic frozen Q64/K64 source pairs; independent Rust `audit.rs` recomputes native `quat_mul_q15`, `quat_conj_q15` and `kv_score` |
| R2 Global gauge symmetry | **PASS, exact discrete law** | 24,576/24,576 transformations `(q,k,f_q,f_k)→(h q,h k,h f_q,h f_k)`, with noncommutative relative-frame conjugation checked on all eight global gauges |
| R3 Frame-label mismatch negative | **PASS, demonstrates fragility** | 3,072/3,072 deliberately inconsistent writer labels change native score; storing a Q8 label unrelated to the actual key frame cannot be accepted |
| R4 Coherent transport repairs wrong semantics | **FAIL as proposed capability** | 768 baseline-wrong actor-associated physical-second source score instances remain wrong under exact coherent gauge transport (12 wrong questions × 64 possible frames); neither correct reciprocal selection nor text generation emerges |
| R5 Actor-agnostic causal frame inference | **NOT IMPLEMENTED** | `SPEC.md` defines only candidate `f(h)`; no learned parameters, hidden-state sufficiency proof or demonstrated next-token credit to a frame estimator |
| R6 Gauge identifiability | **FAIL for absolute-frame identifiability** | A common left global gauge leaves all 24,576 scores unchanged. Absolute Q8 labels cannot be identified from score data alone; fix a gauge by convention or predict relative frames from causal pair geometry |
| R7 Discrete Q8 gradient trainability | **BLOCKED / NOT ESTABLISHED** | `argmax` frame choice is piecewise constant; ordinary original native BPTT cannot update it without a new finite candidate credit rule or smooth, integer-differentiated continuous frame path. No such source-address-free rule was executed here |
| R8 Learned WQ/WK native equivariance | **FAIL for current V4** | AR-009 original WQ commutator nonzero 24/24 and WK 48/48 on real frozen original normalized native inputs; simply adding coherent Q8 metadata after projection does not supply a covariant feature map |
| R9 Complexity and runtime | **CONCEPT VALID, THROUGHPUT NOT RUN** | One extra byte per key per head, 3-bit Q8 entropy; 64D key per head=256 bytes of original `i32` storage. Extra 16 four-coordinate signed permutations per key per head, O(ND) scanning N visible keys, not O(KD) full query, K=8 after ranking; up to 4 heads. No tokens/s, GPU or WASM evidence |
| R10 Project charter compliance | **DESIGN-ONLY PASS** | No source-address truth in harness frame selection (it enumerates all groups), no optimizer, production serving or checkpoint changed; only original AR009 exposed TRAIN receipts loaded. Strict-gradient-heldout and S21 TEST remained untouched |
| R11 Adversarial independent review | **OPEN** | The independent Rust saved-receipt auditor independently recomputed mathematical counts but is not a fresh-context review of design assumptions or original model learnability. Request exact-head PR review before another architectural implementation |

## Most important rejected assumption

**A mathematical group action by itself is not a semantic invariant.** For correctly provided frames, all source scores recover the frozen intrinsic scores, including original wrong physical-source rankings. A physically shifted and differently worded context is not shown to be an exact left-Q8 transformation of the original frozen key/query. Identifying that correspondence requires a relation representation and learned causal frame estimation. Using the known matching actor or gold key to compute relative transport would hide the original unresolved problem and violates the project.

## Strong alternatives to investigate critically

1. A source-address-independent **relative holonomy** derived directly from a pair of causal observed states may avoid the arbitrary absolute gauge, but increases per-entry scoring cost and still must learn semantic binding from next-token loss.
2. A **gauge-equivariant learned geometric projection** would ensure that transformations propagate consistently; it remains possible for all intrinsic keys and queries to point toward the wrong physical source. Source/answer reciprocity is a separate necessary requirement.
3. A finite **Q8 candidate-credit operator** could evaluate all 8 frames against the actual original next-BPE loss under a fixed model and assign native integer credit to frame-selection parameters, but doing this with gold matching source addresses or unscalable per-entry counterfactuals would be unacceptable. This is unimplemented and potentially costly.

## Recommendation and authorization

**ALLOW ONLY AR-011: one bounded, research-only original-next-token frame-credit *reachability* probe plus an exact causal-information sufficiency/refusal test, after an independent reviewer challenges its preregistered order.** Do not authorize production code, codec changes, a GPU training campaign, fresh-test access or model promotion.

An AR-011 run must first prove that the Q8 finite candidate assessment uses the **complete actual original native next-BPE loss** and **every rival source** without gold source labels, not a target-key score disguised as prediction. It must detect an impossible task when different target relations share the same observable causal features. It must preserve original key lag, source memory and sparse/top-eight/copy semantics. If the probe cannot create a nonzero *lawful* frame-credit signal or violates cost/ordinary-preservation, stop and reopen a broader geometric representation review.

**This is an authoring-session design review, not a completed external PR review.** Its verdict permits publishing an AR-010 diagnostic and SPEC for criticism, but no trainable model promotion.
