# AR-017 LAW | Source-address-free geometric scores reach the true hierarchical next-BPE loss

**Scope:** Original frozen UORBFY04, research-only final lexical copy-vote substitution on an otherwise unchanged causal/native hidden state. This is a *native hierarchical loss-coupling* experiment, **not** complete replacement of the earlier KV residual, not native writer/reader parameter-gradient training, and not a deployed language model.

## 1. Two distinct layers of source geometry

The original frozen V4 model consumes a causal token sequence and computes a 64D reader query \(q_t\), each stored physical key \(k_e\), and the native score \(z_e=\operatorname{kv\_score}(q_t,k_e)\) across every visible source. The original serving reader uses top-eight and exact integer sparsemax, then combines retrieved KV value vectors into the hidden state. Its value-copy gate uses a sparse set of original physical entry/token votes for the final lexical output.

AR-017 leaves this **earlier hidden-state KV read** untouched. It replaces only the final coarse/fine lexical *vote distribution* with the already registered AR-016 full-source integer geometric support:

\[
u_e=2^{16}+z_e-\min_j z_j,\quad U=\sum_e u_e,\quad
\widehat w_e=\operatorname{LargestRemainder}_{Q15}
\left(\frac{u_e}{U}\right).
\]

Weights sum to 32768 and remain positive for every sampled 30–34-entry original context. Remainder ties favor the original lower physical entry index. The prototype refuses contexts over 64 source entries, integer overflow or insufficient Q15 resolution; it does not claim general-purpose full source stability or order equivariance at score ties.

Each \(\widehat w_e\) acts on the original observed memory value token \(v_e\), not the correct next BPE \(y_t\). The true stored token is mapped through the original model's unchanged bijective \(\operatorname{vocab\_perm}\) to slot \(s_e\). This defines

\[
C_c=\sum_e\widehat w_e\,\mathbf1[s_e//64=c],\qquad
F_{c,f}=\sum_e\widehat w_e\,\mathbf1[s_e=64c+f].
\]

Both maps use the same actual geometric source weights; \(C\) and \(F\) are original physical *value* support, not a target-address lookup.

## 2. Preserve the actual native lexical output semantics

Let \(r_c\) be the original `ButterflyV4Model::head_dot_q15` coarse score from the frozen original hidden state, and \(r_{c,f}\) the corresponding original fine score conditional on target coarse cell \(c\). Keep the original copy gate \(g\), its Q15 clamping, the original integer `kv_mix_heads` rounding and the original model loss kind.

\[
\ell_c=\operatorname{kv\_mix\_heads}(r_c,[(C_c,g)]),\qquad
\ell_{c,f}=\operatorname{kv\_mix\_heads}(r_{c,f},[(F_{c,f},g)]).
\]

The true next-token objective is **exactly the original native code's hierarchical loss**, for known next BPE target \(y_t\) with \(c^\star=\lfloor\operatorname{vocab\_perm}(y_t)/64\rfloor\), \(f^\star=\operatorname{vocab\_perm}(y_t)\bmod64\):

\[
\mathcal L_{\text{native}}(z)=
\operatorname{loss\_and\_grad\_64}(\ell,c^\star)
+
\operatorname{loss\_and\_grad\_64}(\ell_{c^\star,\cdot},f^\star).
\]

The loss kind and its actual integer parameters are emitted in the original input seal and read by the separate Rust auditor. The true target \(y_t\) enters **only** this loss and offline grading. It never appears in \(z_e\), \(\widehat w_e\), the original memory source token \(v_e\), or the source-coverage entry selection.

A native sham rebuilds the original sparse/cursor lexical votes from the same frozen final-step state and proves exactly equal to the ordinary original `research_native_target_loss_probe` loss; baseline coarse/fine raw vectors, gate and original memory must also match the all-source run. A changed lexical-copy readout using unchanged frozen hidden state must never be called complete full-KV serving replacement.

## 3. Full entrywise finite true-loss perturbation

For **every** physical source index \(e\), including entries absent from positive native top-eight/sparsemax, construct two score-only interventions with all other scores and source values held fixed:

\[
z^{(e,\pm)}_j=z_j\pm1024\,\mathbf1[j=e].
\]

Recompute the entire Q15 normalized source weight vector and its actual original-value coarse/fine lexical vote, then compute \(\mathcal L_{\text{native}}(z^{(e,+)})\) and \(\mathcal L_{\text{native}}(z^{(e,-)})\). Every entry is tested. **The correct source address is not known to, nor selected by, the intervention.**

A nonzero difference from \(\mathcal L_{\text{native}}(z)\) for an originally excluded source means the **real native final hierarchical loss is sensitive to that source's score** through the proposed final copy readout, at the original frozen hidden state. This is a finite local input-score-to-native-loss mechanism. It does **not** establish that a real update of original WQ/WK parameters can realize that score change, or that the loss would improve after learning.

The finite arithmetic can be insensitive when Q15 integer rounding, limited source value mass or original copy gate suppresses an input change. Such zeros must be recorded, not removed. A positive coarse loss difference is not necessarily a fine-loss difference. A reduced loss is not equivalent to a correct emitted word.

## 4. Target-free final-copy lexical output

A separate original-native research method chooses the winning admissible coarse cell from the full-source final copy mixture **without access to the future target**. It then obtains all 64 native fine-cell logits conditional on that chosen cell and chooses the admissible winner with original tie order, again without the next target. It returns the actual BPE that would be emitted by this **final-copy-only counterfactual decoder**.

The readout uses authentic frozen output weights, original native `head_dot_q15`, actual source values and gate; it still retains the original earlier sparse KV hidden-state residual. Its BPE must not be presented as an end-to-end trained new model or proof that flat geometric attention has been solved.

## 5. Falsification and admission gates

AR-017 preregistered a nonzero originally excluded source finite **actual native loss** difference as a *necessary* source-to-prediction-credit gate. Passing it does not qualify the candidate. The separate gates remain: original-source writer causal lag, full source key coverage, Q15 source conservation, actor-conditioned reciprocal source choice, correct **target-free generated next BPE**, original ordinary4/16 preservation, newly blind identities and later native CPU/GPU/WASM qualification.

The original model's prior evidence shows a strong first-source bias. A monotone full-support normalization cannot fix source ordering by itself. It may lower native BPE loss while spreading token votes across many irrelevant entries, degrading general-language prediction. That would be an informative negative result, not a model breakthrough.

## 6. Relationship to future fractal/multiscale research

AR-017 closes the previous *flat source-support-to-native-loss* evidence gap. It does not test whether natural language has fractal intrinsic dimension or whether recursive geometric observers help. The next separate proposal is **AR-018, fractal/metrology and multiscale geometry**, motivated by arXiv:2311.10217 and the user's observer-theoretic framing. It should measure scaling on real R4 states, original linguistic corpora and controls before replacing any learned architecture. That work can reuse source-query/write/readout probes, compare known synthetic fractals with shuffled/random states, and test scaling across context length and representational level. No fractal architecture result is claimed by AR-017.
