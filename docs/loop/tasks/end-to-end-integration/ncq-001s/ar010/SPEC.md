# AR-010 SPEC | A candidate *inferred* writer–reader relative-frame representation

**Classification: design under test, NOT READY to implement or train.** Its geometric law is verified on saved frozen Q64/K64 vectors. Its frame-inference learnability, expressiveness, gradient rules, end-to-end memory alignment and actual answer correctness are not demonstrated.

## 1. The representation

For each physical in-context KV entry `e`, propose an append-only triple

$$
M_e=(k_e,v_e,f_e),\qquad f_e\in Q_8.
$$

Here `k_e\in\mathbb Z^{64}` is the original physical source key, `v_e` its original value/copy provenance, and `f_e` a newly inferred **writer-time frame**. A query at input step `t` has a native query `q_t\in\mathbb Z^{64}` and a newly inferred **reader-time frame** `f_t\in Q_8`. The only permitted relative pairing is

$$
R_{t,e}=f_t\otimes\overline{f_e},\qquad z_{t,e}=\operatorname{kv\_score}\left(q_t,L_{R_{t,e}}k_e\right).
$$

No true source index, answer BPE, correct actor identity label, or future token may enter `f_e`, `f_t`, or `R_{t,e}`. The same frame-inference logic must process every visible entry, including rivals. The source key is lagged by one token: in original `KvMemory` the previous step's `prev_key` becomes the entry's key when the value token is appended. Any descriptor must be lagged and reset with exactly the same provenance, including BOS/reset and extra head state.

For each head a Q8 frame requires **3 bits of information**, stored as one byte in the initial research implementation (8 values). The sign ± is part of the descriptor, although `-g` on a single vector is a global sign that does not change a *shared* dot product. A future exact implementation could compress frame metadata into 3N bits; byte-aligned storage is the accountable design.

The actual original native reader is multi-head (1–4 heads), has K=8 sparse picks, a copy pointer and advancing cursor. A proof for head0 cannot be substituted for multi-head correct text. Every head has its own candidate's `f_{e,h}` and query `f_{t,h}`; when features are enabled, candidate scores must be computed with the transported keys **before** top-eight ordering and sparsemax, preserving original lower-index tie rule and copy-vote path. Crucially, the full resident KV memory scanning path is still O(ND) when all visible entries are scored. Only sparse posterior decoding is K=8, not the source score search itself.

## 2. Gauge invariance, noncommutativity and identifiability

If the represented latent key/query pair is `(k_0,q_0)`, and the original reader and writer frames are truly `f_t,f_e`, then `q_t=L_{f_t}q_0` and `k_e=L_{f_e}k_0`. Exact Q8 relative transport returns `kv_score(q_0,k_0)`.

A **common left global gauge transformation** sends observed query/key vectors and the corresponding descriptors to `(L_h q_t,L_h k_e,h f_t,h f_e)`. Because Q8 is noncommutative, the transported relative frame is conjugated `h(f_t\bar f_e)\bar h`; nevertheless the native dot-product result remains identical. AR-010 checked 24,576 such exact score equalities, over all Q8 query/writer/global-gauge combinations on the frozen original key pairs.

This reveals an unidentifiable global gauge: `f_t` and `f_e` **cannot** be inferred uniquely from paired scores alone. A canonical gauge convention may be chosen, but that convention is not semantic learning. Equally importantly, the transformed-frame scoring law is not true for an arbitrary frame classifier: assigning a descriptor unrelated to the key's formation rotates it incorrectly. In the original AR-010 grid, the deliberately wrong descriptor altered **3,072/3,072** scores.

A **constant frame classifier** is a lawful null control: if `f_t=f_e=1` for every query and entry, the new read reduces exactly to original KV scoring, including its original first-source bias and missing relational correct answers. On historical TRAIN24, the original first source still won 23/24, and the correct physically second source won 0/12 questions. The proposed group operation must not be credited for changing these.

A **cheating frame classifier** using `gold_entry`, `actor_source_index`, the next BPE target or a per-actor dictionary is prohibited and should trigger test refusal, not a positive measured result. Actor-agnostic means no hard-coded names or source-specific routing, **not** that the module may suppress relation cues carried in the causal hidden state.

## 3. Candidate frame inference: explicit, bounded and currently unproven

An admissible future *research-only* candidate is a small native signed-integer quaternion lane state driven by the same recurrent model state available before key writing or query scoring. It may calculate eight discrete Q8 candidate frame scores using only native integer geometry: local projection into a 4-lane rotor-frame statistic, Hamilton products, sign and tie-breaking. The selected descriptor `f=\arg\max_{g\in Q_8} a_g(h)` must use a deterministic lower-index tie rule. There is **no special case** when the context contains a known actor, and no access to future tokens.

This proposal is **not known to be identifiable from next-token prediction**. If two causal contexts with identical hidden state require different correct actor→source mappings, no deterministic frame selector `f(h)` can repair that failure. A proof of sufficiency needs a separate carried relation representation, not just one Q8 orientation.

The original WQ/WK projections fail commutation with known Q8 input transformations; merely inserting a frame label after these projections does not magically make their learned outputs covariant. A legitimate candidate must either (a) define a geometry-covariant projection alongside the learned frame-state descriptor, or (b) show by original native tests that the hidden-state output coordinates already transform according to the proposed `f` action. AR-009 refuted the latter for ordinary frozen WQ/WK under an artificial Q8 input gauge.

No attempt is made to rewrite original WQ/WK here.

## 4. Learning path: prediction only and the hard-selection problem

Training must minimize the original native next-token loss produced by actual hierarchical coarse/fine readout and copy path, with the same target BPE masks and no gold memory address. Any useful loss gradient must propagate through the actual source-scoring/copy/cursor outcome to a frame-estimation parameter.

A hard `Q8 argmax` produces **zero ordinary derivative with respect to frame-choice logits away from ties**. The current original `ButterflyV4Model` reverse pass has no learned frame descriptor and no backpropagation path for it. Thus the mathematically exact `Q8` transport operation **does not qualify as a trainable mechanism** with the existing optimizer merely because WQ/WK gradients are nonzero.

Possible lawful experimental alternatives, all requiring separate preregistration:

- **Finite Q8 candidate-selection credit:** For each candidate `g`, rerun a *true native next-token loss* with that candidate frame and all rival entries. Apply a bounded integer differential update to the native frame-choice parameters from genuine loss deltas, using no gold addresses, with a fixed eight-candidate cost and deterministic ties. This is effectively a local perturbation/finite credit rule, not an ordinary smooth adjoint; runtime and training compute must be disclosed.
- **Continuous S³ descriptors:** Use fixed-point quaternion tangent parameters with explicit native backward adjoints through normalization, composition and per-entry scoring. Prove safe error bounds for two independent approximate frames and deterministic integer train/serve parity, including clipping and the original sparse top-eight selection. The existing tangent common-frame test is insufficient.
- **Gauge-free relative holonomy:** Instead of independent absolute frames, infer a causal relation transport directly from bounded pairwise local geometric state (analogous to existing M1 discrete Flock/Relation/holonomy experiments), with a consistency law on triple compositions. This may avoid a globally unidentifiable orientation, but still requires next-token-derived credit and cannot use the answer/source address.

**Required negative controls** for every future candidate: shuffled writer frames, constant frame, per-entry randomized Q8, swapped actor/value heldout, fixed-predecessor original key lag, source-order reversed physical position, zero frame-gradient, and ordinary language. A source margin change is only diagnostic; correct reciprocal source **and** original native correct next-BPE language must both improve.

## 5. Complexity and memory contract

Original native head0 key: 64×`i32` = **256 bytes/entry** before `KvMemory` metadata and any other heads/values, plus the original real `WQ/WK` projection cost. Per head, adding one byte-aligned frame descriptor is 1 byte/entry, i.e. **0.390625% of key storage** for head0 in isolation. Four heads add 4 bytes/entry to 1,024 bytes of 4-head keys, the same fraction. The pending frame descriptor adds one byte per head for lagged `prev_key` as well.

For each visible entry scored, a 64-dimensional Q8 left multiplication is **16 lane signed coordinate permutations**. This is O(D) per head, O(ND) for N visible entries; a naive four-head implementation is at most 4×64 scalar signed moves per key plus its already existing read score. Original `KV_TOP_K=8` limits *selected sources* after scoring, not candidate scans, so a claim of O(8D) entire read would be incorrect. Whether 3-bit packing, branchless sign/permutation or lazy relative lookup actually improves throughput must be measured on Mac and GPU; no tokens/s claim here.

Storing metadata also affects codec shape, BOS/reset semantics, multi-head `keys_x`, `prev_key_x`, and deterministic CUDA/WASM serialization parity. Therefore a learning candidate must create a **new versioned representation** rather than silently mutate the saved `UORBFY04` format. AR-010 does not change the codec or existing model.

## 6. Required independent review and stop conditions

No model implementation should proceed merely because 3,072 exact relative-score comparisons pass. The next unit should independently challenge the frame selector's access to information, distinguish gauge covariance from semantic sufficiency, and verify a nonzero lawful original next-token learning signal on frame parameters. It should use a freshly defined training/heldout split and real native reciprocal generated answers, alongside original ordinary4/16 and compiled default-operator/copy parity, before any qualification.

**Gate status at close:** exact relative-frame algebra **PASS**, incorrect-descriptor negative control **PASS**, information-theoretic semantic sufficiency **NOT ESTABLISHED**, original next-token training path through frame selection **NOT IMPLEMENTED**, direct source-answer improvement **NOT RUN**, runtime throughput/parity **NOT RUN**. This is an architecture specification awaiting adversarial review, not a claim of solved geometric reasoning.
