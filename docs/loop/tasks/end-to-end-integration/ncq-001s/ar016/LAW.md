# AR-016 LAW | Full-support geometric relation-to-value transport, and its trainability boundary

**Status:** Original native CPU research-only integer observation and independently verified *local score-to-support sensitivity*. This is not an installed V4 serving operator, a learned actor relation, original next-BPE gradient credit or a new generative language model.

## 1. Original physical memory observations and causal value provenance

At the original final input token, each visible original `KvMemory` entry `e` has the 64-dimensional native geometric key `k_e`, Q15 physical value and token `v_e`, and original writer provenance `entry_step[e]`. The native model query `q` and original `kv_score(q,k_e)` are computed from the causal input prefix. The original pending-key writer is one token delayed: the previous `prev_key` is committed with the current input token's value. AR-016 directly replays original `ButterflyV4Model::step` and optimized `ButterflyV4Prepared::step_greedy` with exact per-token parity and checks source writer steps against the actual physical memory.

The proposed joint value transport is **source-address agnostic**: it never looks up the correct actor's memory index or the expected answer to build weights. It scores **all eligible visible native keys**, then uses each entry's **observed** `mem.tokens[e]` and actual `vocab_perm` slot for lexical mass.

## 2. Explicit bounded native integer operator

For original integer scores \(z_e=\operatorname{kv\_score}(q,k_e)\), let

\[
m=\min_e z_e,\qquad u_e=2^{16}+z_e-m>0,\qquad U=\sum_e u_e.
\]

The operator converts every physically visible source to a Q15 value weight. First compute

\[
w_e^{(0)}=\left\lfloor\frac{2^{15}u_e}{U}\right\rfloor.
\]

Let \(R=2^{15}-\sum_e w_e^{(0)}\), and give exactly one additional unit to each of the \(R\) largest fractional remainders \(2^{15}u_e\bmod U\), with original lower physical-index precedence on ties. The output \(\widehat w_e\) sums to exactly 32768.

The *implementation is deliberately bounded*: \(1\le N\le64\), native i64 intermediate arithmetic, original signed integer `kv_score`. All 48 actual frozen test cases have \(\widehat w_e>0\) for every original entry. For arbitrary pathological score spreads, Q15 rounding could zero a small weight, so the harness **refuses** that input rather than claiming unconditional universal positivity. In this tested population, \(N\) ranges from 30 to 34 and the smallest allocated source weight is 604 Q15 units.

The lift uses those **same** weights to represent each *stored value token* lexically. Its source slot is

\[
s_e=\operatorname{vocab\_perm}(v_e),\quad
c_e=\lfloor s_e/64\rfloor,\quad f_e=s_e\bmod64.
\]

Define coarse/fine values by

\[
C_c=\sum_e \widehat w_e\,\mathbf1[c_e=c],
\qquad
F_{c,f}=\sum_e \widehat w_e\,\mathbf1[s_e=64c+f].
\]

Then

\[
\sum_c C_c=\sum_{c,f}F_{c,f}=\sum_e\widehat w_e=32768,\qquad
\sum_fF_{c,f}=C_c.
\]

These relations were checked using original native `kv_copy_coarse` and `kv_copy_fine` on the actual saved physical tokens. This is a **candidate relation-to-lexical support representation**; no new coarse/fine generated-token head is executed.

## 3. Q8 observer-frame covariance

For each of the eight exact Q15 signed-unit quaternions \(Q_8\), left multiplication of each 4D lane is a signed coordinate permutation. If no native clipping occurs,

\[
\operatorname{kv\_score}(L_gq,L_gk_e)
=\operatorname{kv\_score}(q,k_e)
\]

on **every** original source entry. All-source \(\widehat w_e\), coarse mass \(C_c\) and fine mass \(F_{c,f}\) are therefore bit-identical when the same known frame transforms every query/key pair. The original Mac native experiment tested **12,192 exact score equalities** across the 1,524 original query/key entries and eight shared Q8 frames. The independent read-only Rust auditor reproduced them.

For known different frames \(g_q=i,g_k=j\), relative key transport \(g_q\overline{g_k}\) restores all **1,524 original integer scores** and all weights exactly. This **does not** infer either frame, prove linguistic source-order equivariance or imply original unconstrained learned WQ/WK are covariant under context transformations; AR-009 specifically found their original input/output commutators nonzero.

Adding +250,000 to every original integer source score also leaves \(\widehat w\) unchanged exactly because it depends only on score differences. This is an integer score-offset invariance, not a learned semantic symmetry.

## 4. Finite score credit reachability, and what it does not prove

The operator no longer contains the original hard top-eight zero-support masking. For every original entry, evaluate \(\widehat w\) with just that entry's score separately moved by \(\delta=\pm1024\), keeping **all** other scores and observed source values unchanged. The 48 original prompts contain 1,524 physical entries, of which 1,444 had **zero** positive weight under the original native top-eight/sparsemax. All 1,444 original zero-support entries give a nonzero change of at least one Q15 coverage weight under **both** registered score perturbation directions. All 48 actor-associated sources also show such a two-sided response.

This is an exact **finite input-score-to-weight** sensitivity result. It is not an observed original \(\partial\mathcal L_\mathrm{next BPE}/\partial z_e\) nor proof that the native trainable WQ/WK can generate the requisite score change. The original V4 end-to-end hierarchical loss, output head and parameters were frozen throughout AR-016.

Away from score minima, quantization jumps, fractional remainder ties and saturation, a continuous approximation of the normalization has derivative

\[
\frac{\partial\widehat w_e}{\partial z_e}
\simeq\frac{32768(U-u_e)}{U^2},
\qquad
\frac{\partial\widehat w_j}{\partial z_e}
\simeq-\frac{32768u_j}{U^2}\quad(j\ne e),
\]

provided \(e\) is **not** the current minimum-score entry. When \(e\) is the minimum, changing it also changes \(m\); that case has a different piecewise derivative. The tests use **exact integer finite differences**, not these analytical approximations.

An actual next-token learning experiment would need to install a research-only all-source read through *the real native coarse/fine loss*, then trace credit from true next BPE through \(F_{c,f},C_c,\widehat w_e,z_e,q,k_e\) and writer/read projections. It must demonstrate that the credit is nonzero **for previously unselected sources** without providing the matching source index. No such experiment occurred in AR-016.

## 5. Falsifiers, semantic deficiency and runtime

The original source preference ranking is not repaired by this monotone normalization. On the 48 original actor-query pairs, the correct actor-associated source remains preferred on only **23/48**, with **zero complete reciprocal source-selection pairs across 24 factual-passage configurations**. The same ratio holds under the new weights. Full support changes availability of evidence, not discrimination. The original sparse reader had 4/48 actor sources positive; full coverage gives 48/48 positive lexical-value support, but this does not mean the correct value wins, or that the native output head has learned to use it.

The extra work after the original \(O(64N)\) native score scan is \(O(N\log N)\) for deterministic fractional-remainder allocation and \(O(N)\) coarse/fine token mapping. Compared with original top-eight read it introduces **all-source value support**, larger per-step accumulation and a bounded \(N\le64\) research-specific refusal. It has not been benchmarked for token throughput or implemented in CPU/GPU/WASM serving.

The full-support allocation is not claimed to be invariant under arbitrary source-index permutations when integer remainder ties occur: the registered tie rule explicitly favors lower physical indices. Reordered source facts also change the upstream original query/key history. A genuinely learned relation mechanism must reject the positional/first-source shortcut rather than merely replacing sparse zeros with positive mass.

**Next design gate:** A source-address-free **joint relation-conditioned** output function must distinguish the two queried actors in their causal geometric states, update the same per-entry weights from genuine next-BPE learning credit, preserve original one-token writer provenance, and overcome the raw lexical coarse-cell prior without selecting the gold answer cell. Demonstrate fresh-identity reciprocal correct source and actual correct emitted BPE and ordinary4+16 nondegradation before model promotion. The finite score-to-support certificate alone is insufficient.
