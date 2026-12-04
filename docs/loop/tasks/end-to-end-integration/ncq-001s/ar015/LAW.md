# AR-015 | Joint geometric source-to-lexical binding contract

**Status: proposed operator law, tested with archived native vectors and copied values; no model was trained, no actual altered-model greedy token was generated, and no new lexical competence is claimed.** The two registered residual strengths fail to recover any correct coarse-cell output. This is a design falsification, not a success claim.

## 1. Intrinsic source and lexical representations

Let each in-context source memory entry contain its original geometric writer key \(k_e\in\mathbb Z^{64}\), a value token \(v_e\in[0,4096)\), and the original physical writer provenance \(e\). A causal query produces \(q_t\in\mathbb Z^{64}\). Both are observable from the original native model. A head enumerates all visible entries with the original native score, top-eight and integer sparsemax:

\[
z_{t,e}=\operatorname{kv\_score}(q_t,k_e),\qquad
p_{t,e}=\operatorname{sparsemax}_{Q15}(\operatorname{top8}(z_t))_e.
\]

The original vocabulary permutation defines the **known source value's** lexical slot \(s_e=\operatorname{vocab\_perm}(v_e)\), coarse cell \(c_e=\lfloor s_e/64\rfloor\), and fine slot \(f_e=s_e\bmod64\). The source value comes from the physical memory entry, not from the future correct answer. The design must retain its one-token-delayed key/provenance and its cursor behavior.

For every head \(h\), define a joint geometric-to-lexical lifted vote:

\[
C^{(h)}_{c,f}(q_t,K,V)
=\sum_{e \in \mathrm{support}_h(t)}
p^{(h)}_{t,e}\;\mathbf 1[(c_e,f_e)=(c,f)].
\]

Its coarse marginal is \(C^{(h)}_c=\sum_f C^{(h)}_{c,f}\). The same causal source weights therefore determine both **which memory relation is retrieved** and **which lexical output token it may support**. That shared weighting is the binding contract, rather than an independently fitted source-address classifier and a separately fitted lexical lookup.

The initial test uses the original recorded `actual_voted_slots` (sparse picks, or native cursor where present) and the original gate \(g_h\in[0,32768]\). No matching source is forced into support, and no actor name is inspected by the operator.

## 2. Native integer residual coarse operator (tested)

The original V4 lexical copy layer uses a convex mixture:

\[
m_c=\operatorname{round}_{15}
\left[(32768-\sum_h g_h)\,r_c
+\sum_h g_h C^{(h)}_c\right],
\]

where \(r_c\) is the raw learned coarse lexical score. This can increase a negative \(r_c\) toward zero without any positive target-token vote, as AR-013 measured. We therefore preregistered a distinct **residual** bridge which retains the raw head rather than attenuating it:

\[
b_c=\operatorname{round}_{15}
\left(\sum_h g_h C^{(h)}_c\right),\qquad
\ell_c^{(G)}=\operatorname{sat}_{i32}(r_c+G\,b_c),
\]

for exactly \(G\in\{0,1,2\}\). Here \(\operatorname{round}_{15}(x)=(x+2^{14})\gg15\), using signed arithmetic-right shift, and the source's actual token determines the cell. A zero gate, empty vote list or \(G=0\) must reproduce \(r_c\) **bit-for-bit**.

The output coarse choice is \(\arg\max_{c\in\mathrm{admissible}}\ell_c^{(G)}\), with the original deterministic lower-index tie preference. All 64 candidate cells are scored. The future target token is used **only after selection** for offline measurement of whether the selected coarse cell matches the expected BPE's coarse slot.

This is **not** an implemented production decoder. The original native AR-013 traces contain the selected coarse cells' fine logits, but not fine logits for arbitrary new coarse winners. Therefore a coarse match under \(\ell^{(G)}\) is only an *upper bound on possible generated-answer correctness*, never evidence that native greedy emitted a correct BPE. No gain is selected per question.

### Conditional fine extension (specified, not run)

For a candidate coarse cell \(c\), the compatible fine residual would use the **same source weights** and its stored value's fine position:

\[
b_{c,f}=\operatorname{round}_{15}
\left(\sum_h g_h C^{(h)}_{c,f}\right),\qquad
\ell_{c,f}^{(G)}=r_{c,f}+G\,b_{c,f},
\]

with signed saturation, genuine coarse/fine admissibility, and the real original next-BPE loss. This is a required next implementation path, not a tested AR-015 fine decoder. The fine-mass partition identity was tested, not its generated result.

## 3. Group action and source permutation invariance

The eight exact Q15 signed-unit quaternions \(Q_8=\{\pm1,\pm i,\pm j,\pm k\}\) act on each of sixteen 4D quaternion lanes by Hamilton left multiplication. With no clipping, they are exact coordinate signed permutations. Thus the native integer source score is invariant to a **shared** frame:

\[
\operatorname{kv\_score}(L_gq,L_gk)
=\operatorname{kv\_score}(q,k).
\]

This was verified for all eight shared frames on **48 genuine original frozen source query/key pairs**, i.e. **384/384 native integer score comparisons**.

For distinct exact writer and reader frames \(g_k,g_q\), the key-to-reader relative transport is \(g_q\overline{g_k}\). Its native composition restores the original score on all \(48\times8\times8=\mathbf{3,072}\) pairings. These are exact group-law tests, not learned context-frame inference.

Since the lexical lift is a sum over the native source votes, permuting complete \((e,p_e,v_e)\) tuples without changing their eligibility preserves \(C_{c,f}\) and \(\ell^{(G)}\). On all 96 archived readout states, both gain1 and gain2 projections were bit-identical under reversal of the real voted tuples (**192 exact tests**). This does **not** claim permutation invariance of the full native pointer when tie-breaking depends on a physical entry index, cursor steps advance, or source order changes the causal language history.

## 4. Conservation and necessary support

For nonnegative Q15 source weights:

\[
\sum_{c,f}C^{(h)}_{c,f}=\sum_e p^{(h)}_{t,e},
\qquad
\sum_f C^{(h)}_{c,f}=C^{(h)}_c .
\]

The harness checked every fine sum for each recorded coarse cell (**96×64 = 6,144**) against the original `kv_copy_fine` and `kv_copy_coarse` primitives. The independent saved-only Rust auditor reproduced these identities.

If the correct stored token never receives a positive vote, its specific \(C_{c^\ast,f^\ast}\) is zero. A global residual gain cannot create direct positive evidence for that source value; it can still change a coarse ranking through **other** source votes. This distinction is vital: no value-conditioned gradient can originate in a currently absent hard top-eight/sparsemax support without an additional permitted source-coverage/credit mechanism.

In the archived 96 original native readout states, the correct target token has actual positive voted weight in only **21/96**. Thus **75/96** have zero direct correct-value vote and cannot be repaired by merely increasing that value's existing vote.

## 5. Bounded fixed-gain falsifier

The registered \(G=0,1,2\) experiment used the 96 original saved AR-013 native final readout states. Both positive residual gains preserved all algebraic invariants but selected the correct expected coarse cell **0/96**. Gain1 changed the raw coarse winner **0/96**, while gain2 changed it in **14/96**; none of those changes selected the expected coarse cell. The joint bridge is therefore active at gain2, but insufficient for source-to-output correctness.

An **exploratory, posthoc structural certificate**, not a new preregistered gain, provides a stronger explanation. If an admissible rival cell \(c\) has both \(r_c>r_{c^\ast}\) and \(b_c\ge b_{c^\ast}\), then for every nonnegative real \(G\) in the unsaturated additive regime:

\[
r_c+Gb_c > r_{c^\ast}+Gb_{c^\ast}.
\]

That competitor always defeats the target cell regardless of gain. The independently coded auditor found this domination witness in **83/96** original states. This is an unsaturated **fixed-source-weight residual-family limitation**, not a proof about arbitrary nonlinear heads, changes to geometric source selection, or extreme integer saturation where clipping can create ties. Of 21 actual target-vote states, 8 also have such a dominating rival. The other 13 are *not certified impossible* by this condition, but neither registered gain succeeded there.

## 6. Prediction-derived joint credit path (specification only)

A viable future operator must share **the same actual causal source weights** between source election and lexical scoring. A simplified unsaturated, fixed-support adjoint for true next-BPE training loss \(\mathcal L\) is:

\[
\frac{\partial\mathcal L}{\partial p_{t,e}}
=
\frac{G\,g_h}{32768}\left(
\frac{\partial\mathcal L}{\partial \ell_{c_e}}
+
\frac{\partial\mathcal L}{\partial \ell_{c_e,f_e}}
\right),
\]

with the conditional fine term included only when that branch is actually evaluated. Real native training must use the original **hierarchical next-token coarse/fine loss**; its target token may enter this loss, but must never be an inference input or a source key selector. Fixed-point rounding, clipping and sparsemax require the corresponding native integer adjoints or bounded finite-difference alternatives, not floating inference operators.

On a fixed active sparsemax set \(A\), a continuous surrogate's score adjoint has the subtract-mean form:

\[
\frac{\partial\mathcal L}{\partial z_e}
=
u_e-\frac1{|A|}\sum_{j\in A}u_j\quad(e\in A),
\]

with \(u_e=\partial\mathcal L/\partial p_e\). Outside support and at discontinuous top-eight/cursor boundaries, this formula is **not** an ordinary differentiable path. A future design must provide a causal exploration/coverage mechanism for unselected sources that learns from genuine next-BPE signal without reading the correct source address. A blind fixed global copy gain does not do this.

Because \(z_e\) is a geometric query-key pairing, a lawful adjoint from \(\ell\) through \(p\), \(z\) and original writer/reader geometry can in principle jointly train source and lexical binding parameters. **AR-015 does not implement or demonstrate that training path.** Claiming full learnability from a valid algebraic chain alone would repeat the error that prior AR-012–014 experiments exposed.

## 7. Proposed next design gate

The next unit must explicitly distinguish three independent necessities: (a) causal actor-conditioned source discrimination under changed fact order and new identities; (b) compatible lexical value transport that cannot be drowned by a globally dominant raw coarse cell; and (c) real next-BPE-only credit that reaches previously unselected candidate sources without a gold source-address target.

It should start with formal local geometric candidate operators and negative controls, then implement a research-only original-native prototype **only after** a truly independent source/evidence review. Promotion requires actual native reciprocal source choice, actual generated correct BPE on genuinely fresh actor/value pairs, ordinary4+16 nondegradation, reference/prepared parity and later CPU/GPU/WASM qualification. No S.21 TEST unsealing or production model replacement is authorized here.
