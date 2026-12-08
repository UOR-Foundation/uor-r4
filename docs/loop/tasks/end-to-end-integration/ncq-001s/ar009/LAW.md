# AR-009 | Formal observer-frame transport law and its native V4 limitation

**Status: an exact algebraic kernel law has been verified; a working context-invariant learned language model has NOT been demonstrated.** This is a research specification for future critical review, not a serving change.

## 1. Objects and representational domain

Native KV head0 uses a 64-dimensional vector, identified with 16 consecutive quaternion coordinates:

$$
x=(x_1,\ldots,x_{16}), \quad x_i\in\mathbb Z^4 .
$$

A native quaternion multiplication uses Hamilton product with symmetric Q15 rounding, `round_shift_q15` and `ACT_CLAMP`; the original exact scoring primitive is

$$
S(q,k)=\operatorname{clamp}_{i32}\!\left(\left\lfloor\frac{\sum_{i=1}^{64} q_i k_i+2^{17}}{2^{18}}\right\rfloor\right).
$$

This formulation of arithmetic right shift is exact for the native Rust implementation. There is **no dense matrix multiplication, exponentiation or softmax** in this mathematical primitive. To avoid confusing quaternion representation and user-visible semantics, `q,k` are original geometric vectors, not actor IDs or memory addresses.

## 2. Exact Q8 subgroup

For eight integer unit quaternions `Q8={±1,±i,±j,±k}` represented as exactly one signed coordinate of magnitude `2^15`, the Hamilton product in the project's Q15 implementation acts by exact signed permutation on each four-vector, provided the bounded result does not clip. Let `L_g(x)=g⊗x` act independently on all 16 lanes.

Then for all original source keys and queries under test:

$$
\langle L_gq,L_gk\rangle=\langle q,k\rangle ,
\quad S(L_gq,L_gk)=S(q,k).
$$

**Proof:** Each `L_g` in Q8 is a signed coordinate permutation. It preserves each coordinate product sum exactly as an integer. Every product is a multiple of `2^15`, so native Q15 round-shift introduces no error. The original `kv_score` receives identical dot-product accumulation, including its integer rounding and tie order.

The full 8×8 group table, closure and inverse are checked by a native Rust unit test.

## 3. Different query and writer observer frames

Suppose intrinsic vectors `q0,k0` are carried in independently chosen frames `gq,gk`:

$$
q_{obs}=L_{g_q}q_0,\qquad k_{obs}=L_{g_k}k_0.
$$

The relative key-to-query transport is

$$
T_{q\leftarrow k}=g_q\otimes\overline{g_k}
$$
and, for Q8,

$$
S\big(q_{obs},L_{T_{q\leftarrow k}}k_{obs}\big)=S(q_0,k_0).
$$

**Proof:** By associativity and exact unit inverse, `T gk = gq`. Consequently both scored vectors are represented in the same query frame. This restores the original integer dot product, not merely its sign.

The AR-009 original native frozen evidence checks **48/48 exact restorations** for `gq=i, gk=j`. Without relative transport, those 48 scores all change, and **11/24** actual two-source pairwise score rankings flip. This is a negative control for **frame miscomparison**, not evidence of improved semantic accuracy.

## 4. Approximate continuous S³ gauge and explicit finite precision

The native `unit_quat_from_tangent_q15(5000,-11000,9000)` produces an approximate unit Q15 quaternion `u`, not necessarily exact `||u||²=2³⁰`. Define `s=||u||²/2³⁰`. On a four-dimensional nonclipped lane, exact real multiplication by `u/2^15` scales squared norm by `s`. Each output component then rounds by at most 1/2 integer unit. The error vector has four-dimensional Euclidean norm no larger than 1.

For input vectors `x,y` at that lane, the absolute dot-product error is bounded conservatively by

$$
E(x,y,u)\le |s-1|\|x\|\|y\|
+\sqrt{s}(\|x\|+\|y\|)+1 .
$$

Sum the 16 lane-specific bounds, divide by `2^18` and add 2 integer score units as a conservative allowance for score rounding. This bound is **sample-specific**, only for common known `u` with no clipping and safe multiplication; it does not assert exact invariance for arbitrary S³ or a universal hardware tolerance.

In the 48 actual frozen source/query scores, native error was at most **1 score unit**, the largest computed conservative bound was **10**, and **29/48** score outputs were exact. Every included gauge-transformed Q15 coordinate remained strictly inside `ACT_CLAMP`. The separate saved-only Rust audit independently recomputed these bounds.

The two-frame approximate law would require accumulated multiplication, inversion, normalization and saturation bounds, which **AR-009 does not establish**. Never promote the exact Q8 subgroup theorem to all continuous S³ without additional work.

## 5. A direct counterexample in the current learned V4 projection pipeline

Let `n_q` be the original final normalized KV input and `n_k` the original source-key-predecessor normalized input, measured from the frozen native inference. Compare, at the head0 output,

$$
\Delta_Q(n_q,g)
= W_Q(L_g n_q)_{0:64}-L_g\big(W_Q(n_q)_{0:64}\big),
$$
$$
\Delta_K(n_k,g)
= W_K(L_g n_k)_{0:64}-L_g\big(W_K(n_k)_{0:64}\big).
$$

Here the same exact signed-permutation quaternion `g=i` is applied to all `dim/4` native KV input quaternions **before** the original learned butterfly projection. The second term rotates the *actual* original physical key/query, whose `WQ/WK` provenance was asserted against the original cached runtime projection and native physical KV memory entries.

Results: **WQ commutator is nonzero 24/24**, **WK commutator nonzero 48/48**. Median output difference in native coordinate L2 units was **300,588** (WQ) and **298,442** (WK), with maximum single-coordinate discrepancies **129,845** and **111,988** respectively. These large differences occur even for a transformation that is mathematically exact at the quaternion/score layer. They are operator-specific counterexamples to assuming that an arbitrary learned `ButterflyLinear` is already equivariant under quaternion frame changes.

**Scope:** WQ/WK were never constrained to be quaternion-equivariant, so failure of this unrequested law is not a software bug or a full explanation for bad actor retrieval. The frozen model's real source-history changes are not guaranteed to be Q8 gauges. This result motivates, but does not demonstrate, a different architectural constraint.

## 6. Proposed lawful relative-frame representation (not implemented)

A future native variant could attach to each written source key an **inferred frame descriptor** `f_k` computed from the original writer hidden state and maintain a query frame descriptor `f_q` from the original reader hidden state. The relative comparison would be

$$
S\left(q_{obs},L_{f_q\otimes\overline{f_k}} k_{obs}\right)
$$

for exact finite Q8 frames, or a properly certified approximate continuous version after fixed-point error analysis. Frame labels must be produced solely by an actor-agnostic permitted geometric mechanism **without access to the true matching source, correct value, answer key or the future target BPE**. Each memory entry carries its frame when written; the read must score all eligible entries under their recorded frames without looking up the correct one by supervised address.

Frame extraction and contextual relation binding are not provided by the algebra. In particular, an arbitrary global frame transformation shared by all queries and keys is an unidentifiable *gauge*, not learned task knowledge. The proposal succeeds only if a native next-token-only gradient can learn the internal `q0,k0` relationship and its contextual transport reliably.

An acceptable candidate must have lawful integer quaternion/structured operators, O(D) per-key extra transport at most (and explicit runtime budget), no dense attention/matrix multiply/softmax, deterministic CPU/GPU/WASM parity, and real native output checks for reciprocal selection and ordinary-language preservation. An exact quaternion toy score invariant alone does **not** qualify any language-model milestone.

## 7. Falsifiers and next design gate

- One common-frame Q8 native score discrepancy without saturation invalidates the exact operator theorem or implementation.
- One incorrect Q8 relative-frame score restoration invalidates composition/inverse handling.
- An observed arbitrary tangent score error above its predeclared per-sample error bound invalidates the fixed-point proof or implementation.
- If original WQ/WK commutators actually vanish under all specified frozen states, the assumed local architectural counterexample is invalid. They did not vanish in this developmental sample.
- A future learned frame descriptor **fitted from a gold source address**, selected target BPE or actor-specific rule fails the project charter regardless of toy accuracy.
- A future trained candidate that does not improve true reciprocal source election and generated second-fact BPE on fresh identities with ordinary4+16 preservation also fails the integration bar.

The next bounded unit should be a written **actor-agnostic frame extraction and binding specification plus independent adversarial challenge**, before optimizer or serving edits. A subsequent research-only native integer prototype can then test whether relative-frame transport is learnable through original next-token credit, with no shortcut labels. No source-address oracle, no speculative architecture promotion, no reopening sealed S.21 TEST.
