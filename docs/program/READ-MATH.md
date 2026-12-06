# The mathematics of a softmax-free read (6 Dec 2026)

**In one paragraph.** Toward the working chat model (goal lock, Casey 6 Dec): the missing piece is a read that recalls a told fact when the question words it differently. This page states attention as a mathematical object, proves which parts of it the charter's allowed operations can reproduce and with what error, proves which parts no read can supply, and derives three harness cells with predicted outcomes. It trains nothing and moves no headline (**M2 blind 21/128, bar 52/128, not moved**). It is a proposal, not a rule source. It is the companion of `docs/program/READ-SURVEY.md` (PR #4614: what is published); this page is what follows from the definitions.

Claim labels: **[std]** a textbook result, stated with its proof or proof sketch here; **[paper]** read from the cited paper this session; **[memory]** cited from memory, not fetched this session; **[mine]** my derivation, measured nowhere; **[checked]** computed this session by exact binomial sums or simulation in a scratch script that is not committed (harness cell H-A in section 7 re-measures those numbers in Rust).

Notation: a store of N entries `(k_j, v_j)`; a query `q`; score `s_j = s(q, k_j)`; gold index `g`; margin `Δ = s_g − max_{j≠g} s_j`. Sign codes are vectors in `{+1,−1}^n`; `d_H` is Hamming distance.

## 0. Negatives first

1. **The mathematics does not produce paraphrase recall. It locates where it must come from.** Prop 2.2: a wording that was never paired with its key and shares no context statistics or sub-tokens with it is answered at chance by every mechanism, softmax included. Prop 2.3 and Thm 6.1: a read can re-weight what the trunk's features already separate and nothing more. The read arithmetic is the solved part; the representation is the unsolved part.
2. **The trunk as built has already failed the property section 6 requires.** In-house per-coordinate probes on frozen frames at native positions gave 35% against chance 26% (claude-504) and 67% on new identities with a full-rank map (claude-499). So no read from this page is predicted to work on the current trunk's single-position frames. That is a prediction of failure, recorded.
3. **All three lawful attention weights have exactly zero score gradient in the regime a sharp read works in** (Prop 5.1). This is a property of the functions CHARTER 3.3 names, not a bug in the earlier trainers. A separate margin loss on the scores is required for any learned key. Whether that loss converges on integer butterfly maps is unmeasured; the one published attempt to ternarise query and key maps failed to converge [paper, 2406.02528, quoted in READ-SURVEY].
4. **Every bound in section 4 assumes independent code bits.** Trained or counted codes are correlated, which lowers the effective number of bits. The bit law is therefore a floor on the bits needed, not a guarantee.
5. **A fixed-size memory cannot be the read** (Thm 3.1, Prop 3.2). This closes, by proof, every design whose state does not grow with the context: bundles, linear-attention states, delta memories sized below the number of bindings.
6. **Three charter questions are open and are not mine to settle**: whether a sum-normalised bucket-collision weight is a "renamed normalised exponential" under CHARTER 3.2 (4.2); whether a fixed hash of trained features counts as a computed address under TRUNK-SPEC C3 (4.2); whether a product over quaternion blocks is a "bounded integer dot product" (4.5). Each is flagged where it arises, with the lawful fallback.
7. Not done: no proof here is machine-checked; the Performer variance formula and the kernel efficiency table are from memory; nothing was run on real text.

## 1. Attention as a kernel smoother

**Definition 1.1 (Nadaraya–Watson read).** Given a kernel `K ≥ 0`, the read is

```
m(q) = Σ_j K(q, k_j) v_j / Σ_j K(q, k_j).
```

This is the Nadaraya–Watson regression estimator (Nadaraya 1964; Watson 1964) [std]. One softmax attention head is this estimator with `K(q,k) = exp(β⟨Aq, Bk⟩)` for learned linear maps A, B (the kernel reading of attention is Tsai et al. 2019 [memory]).

**Proposition 1.2 (it is a Gaussian kernel with a norm prior) [std].** `exp(β⟨q,k⟩) = exp(β‖q‖²/2) · exp(β‖k‖²/2) · exp(−β‖q−k‖²/2)`. The first factor cancels in the ratio. So softmax attention is the Gaussian-kernel smoother with bandwidth `h = β^(−1/2)`, times a per-key prior `exp(β‖k_j‖²/2)`.

*Consequence.* With unequal key norms the read prefers long keys regardless of the query. claude-480 measured home keys 1.23 to 1.35 times longer and flipped 85 of 365 failing rows by normalising. Every kernel below is therefore defined on normalised keys or on sign codes, where the prior is constant.

**Proposition 1.3 (what the exponential buys: isolation) [std].** The softmax weight on the gold entry satisfies `w_g ≥ 1 − (N−1)·exp(−βΔ)`.

*Proof.* `w_g = 1/(1 + Σ_{j≠g} exp(−β(s_g − s_j))) ≥ 1/(1 + (N−1)e^(−βΔ)) ≥ 1 − (N−1)e^(−βΔ)`. ∎

So an unmixed value (F3 in the survey) needs `βΔ ≥ ln((N−1)/ε)`. The exponential converts an additive score margin into isolation that degrades only logarithmically in N. It does not create the margin.

**Proposition 1.4 (for a hard read the kernel shape is irrelevant) [std].** If K is a strictly increasing function of the score, then `argmax_j K(s_j) = argmax_j s_j`. A top-1 read returns `v_g` if and only if `Δ > 0`. In radius form: if `d_H(q,k_g) ≤ r < d_H(q,k_j)` for all `j ≠ g`, top-1 by `s = n − 2 d_H` returns g.

So for retrieval the exponential is replaceable by any monotone function, including the identity followed by top-1, which CHARTER 3.3 allows. What cannot be replaced is `Δ > 0`.

**Proposition 1.5 (the charter's lawful weights are the classical compact kernels) [mine, from std facts].** Let keys and query have unit norm, so `⟨q,k_j⟩ = 1 − d_j²/2` with `d_j = ‖q − k_j‖`.

- sparsemax (Martins and Astudillo 2016): `w_j = (β⟨q,k_j⟩ − τ)₊ = (β/2)(h² − d_j²)₊` with `h² = 2(1 − τ/β)`. This is the **Epanechnikov** kernel `(1 − u²)₊`, `u = d/h`.
- entmax15 (Peters, Niculae and Martins 2019): `w_j = (β⟨q,k_j⟩/2 − τ)₊² ∝ (h² − d_j²)₊²`. This is the **biweight** kernel `(1 − u²)₊²`.
- top-k with equal weights is the **uniform** kernel with a k-nearest-neighbour bandwidth.
- entmax-α in general is `(1 − u²)₊^(1/(α−1))`; `α → 1` gives the Gaussian, which is softmax.

In all three lawful cases the threshold τ is set by the data so the weights sum to one: an adaptive bandwidth.

*Why this matters.* In kernel regression the shape of the kernel changes the constant of the error by a few percent: relative efficiencies are Epanechnikov 1.000, biweight 0.994, Gaussian 0.951, uniform 0.930 (Silverman 1986, Table 3.1 [memory]). The quantities that decide the estimator are the **bandwidth** and the **metric**, that is, the space in which distance is taken. Combined with Prop 1.4: softmax-free attention is not an approximation problem. Sparsemax attention on normalised keys already *is* a Nadaraya–Watson smoother with the kernel that is optimal in mean squared error. The in-house reads did not fail for lack of an exponential.

## 2. What paraphrase recall needs

**Definition 2.1.** Let Ω be the set of token spans and `~` the relation "names the same stored fact". A read has key map φ, query map ψ and score `s(x', x) = S(ψ(x'), φ(x))`. It **recalls with margin γ** on a context if for the query span x' and its gold span `x_g ~ x'`, `s(x', x_g) − s(x', x_j) ≥ γ` for every other stored span `x_j`.

Paraphrase recall is: margin `γ > 0` when `x'` and `x_g` are different strings. By Prop 1.4 nothing else is needed for a hard read, and by Prop 1.3 `γ ≥ ln(N/ε)/β` is needed for a soft one.

**Proposition 2.2 (no free paraphrase) [mine].** Let an alias map π be drawn uniformly from the bijections between A aliases and A keys. Suppose the learner's parameters and the context are independent of `π(a)` for a particular alias a (a was never paired with its key, shares no sub-token with it, and no other text depends on `π(a)`). Then any mechanism answers a query on a with success probability at most `1/M`, where M is the number of stored candidates.

*Proof.* Conditioned on everything the mechanism sees, `π(a)` is uniform over the candidates consistent with the rest of π, of which at least M are stored; the output is a function of what it sees. ∎

This is the harness's "held-out aliases 0%" result (claude-524) stated as a theorem. It means an "unseen wording" cell is only meaningful if it says **which evidence** links the wording to the key. There are exactly three kinds:

- **E1 paired evidence.** The wording occurred with its answer in training, so a pointer label exists.
- **E2 distributional evidence.** The wording and the key occur in the same contexts in unlabelled text (the distributional hypothesis, Harris 1954 [memory]).
- **E3 sub-token evidence.** They share pieces ("employ-ed", "employ-er"), which is partial exact match.

A softmax transformer has no fourth source. Its advantage on paraphrase is that E1 and E2 are absorbed into its embeddings by gradient over a large corpus, not that its read does anything a top-1 kernel read cannot.

**Proposition 2.3 (the key must span the binding) [mine].** Suppose the key at a position is a function of the last w tokens only. Take two contexts that agree on the w tokens before a value and differ in the entity named more than w tokens earlier, and a query naming one entity. Then every read assigns both value positions the same score and returns the wrong value in at least one of the two contexts.

*Proof.* The keys are equal, so scores are equal for any query; one tie-break is wrong in one context. ∎

The trunk is a two-to-four token device (TRUNK-SPEC E2; claude-521). So a single-position key cannot bind "Bob" to "Initech" across "Bob is employed at Initech". Either the key is composed over the sentence (by layers, or by a first read that writes into the position), or the read scores a set of positions jointly (4.6). The published lower bound says the same thing for transformers: one layer cannot solve the induction task unless heads × width × precision is Ω(n), two layers can with constant width [paper, Sanford, Hsu and Telgarsky, 2408.14332].

## 3. The store must grow

**Theorem 3.1 (rank bound) [std].** Let a memory hold `S = Σ_j v_j φ(k_j)ᵀ` with `φ(k) ∈ R^m`, read by `v̂(q) = S ψ(q)`, `ψ(q) ∈ R^m`. If `N > m`, there are values `v_1..v_N` that are not all recalled exactly.

*Proof.* `v̂(k_i) = Σ_j v_j G_ji` with `G = Φ Ψᵀ`, an N×N matrix of rank at most m < N. So `G ≠ I`, and some unit value vector is not reproduced. ∎

This covers every additive fixed-width memory at once: linear attention, random-feature attention, HRR and VSA bundles, the count-sketch table (harness R2), and a delta-rule state. With a cleanup step (nearest codeword) the bound softens but stays linear:

**Proposition 3.2 (bundle capacity) [mine; the form is Plate 1995 [memory]].** Bind M pairs by coordinate product into `B = Σ_j k_j ⊙ v_j`, with independent uniform sign codes of length n. Reading with `k_g` and cleaning up to the nearest of V candidate values fails with probability at most `(V−1)·exp(−n/(4(M−1)))`. So `M − 1 ≤ n / (4 ln(V/ε))` suffices for error ε.

*Proof sketch.* `k_g ⊙ B = v_g + noise`, each noise coordinate a sum of M−1 independent signs. For a wrong candidate u differing from `v_g` on about n/2 coordinates, the score difference is n plus a sum of `(n/2)(M−1)` independent terms of size 2. Hoeffding, then a union bound over V−1 candidates. ∎

At n = 4,096 counters, V = 4,096 and ε = 0.05 this is M ≤ 91 pairs: about 45 integer counters per stored pair. A store holds the same pair in one key code and one token id. The count-sketch model (noise variance `64M/w` per bit sum for 8 hashes into w cells) puts R2 at 2^12 cells near 10% on COPY at 4,096 and 2^16 cells in the mid-90s; the harness measured 9.2% and 95.6% [mine, rough; REPORT claude-524].

**Counting form [std].** Any state of B bits that returns N values from an alphabet of size V exactly needs `B ≥ N log₂ V` (the same counting gives the `Ω(N)` bounds of Zoology and Jelassi et al., quoted in READ-SURVEY).

**Consequence.** The read is a store with one entry per binding. Fixed-size designs are closed by Thm 3.1, not by taste.

## 4. Allowed kernels, with bounds

### 4.1 Sign codes and the Hamming kernel

**Theorem 4.1 (identity) [std].** For `a, b ∈ {+1,−1}^n`, `⟨a,b⟩ = n − 2·d_H(a,b) = n − 2·popcount(a XOR b)`.

**Theorem (Goemans–Williamson 1995; Charikar 2002) [std].** For a random hyperplane with normal r, `P[sign⟨r,x⟩ ≠ sign⟨r,y⟩] = θ(x,y)/π`. So for n independent hyperplanes `d_H/n` estimates `θ/π` with `P(|d_H/n − θ/π| ≥ t) ≤ 2·exp(−2nt²)`, and the kernel being estimated is `1 − 2θ/π = (2/π)·arcsin(cos θ)`, which is positive definite.

**Theorem 4.2 (bit law) [mine, Hoeffding].** Let each bit of the query agree with the gold key independently with probability `p₊` and with each other key with probability `p₋ < p₊`; put `δ = p₊ − p₋`. Then top-1 by Hamming score fails with probability at most `(N−1)·exp(−n δ²/2)`. So

```
n ≥ 2 ln(N/ε) / δ²   bits suffice.
```

*Proof.* The agreement difference between gold and one distractor is a sum of n independent terms in [−1, 1] with mean δ; Hoeffding gives `exp(−nδ²/2)`; union over N−1 distractors. ∎

The bound is loose by a factor of 3 to 4. Exact values (smallest n with at least 95% top-1 accuracy, ties counted wrong, `p₋ = 1/2`) [checked]:

| `p₊` | meaning | N = 64 | N = 512 | N = 4,096 | bound at 4,096 |
|---|---|---|---|---|---|
| 1.00 | exact key | 11 | 14 | 17 | 91 |
| 0.90 | 10% of bits flipped | 23 | 30 | 37 | 142 |
| 0.75 | cosine 0.71 | 67 | 89 | 110 | 363 |
| 0.667 | cosine 0.5 | 155 | 206 | 255 | 812 |
| 0.60 | cosine 0.31 | 436 | 580 | 720 | 2,263 |
| 0.55 | cosine 0.16 | 1,741 | 2,323 | 2,884 | 9,051 |

Note: `p₊ = 1 − θ/π`, so 0.75 is θ = 45° (cosine 0.71), 0.667 is 60°, 0.60 is 72°, 0.55 is 81°.

Three readings.

- **Exact keys are nearly free**: 17 bits at 4,096. The harness's exact cells pass for this reason and say nothing about paraphrase.
- **Cost rises as 1/δ².** A paraphrase whose code agrees on 60% of bits needs about 720 bits per key at 4,096; one at 55% needs about 2,900. `n·δ²` is the conserved quantity: about 4.3, 5.7 and 7.2 at N = 64, 512 and 4,096 for 95%.
- **Hard negatives move `p₋`, not `p₊`.** A distractor sharing half the key (`p₋ = 0.75`) raises the exact-key requirement from 17 to 40 bits and the `p₊ = 0.9` requirement from 37 to 191 [checked]. The averaged-frame keys of claude-491/492 shared 5 of 6 frames with their neighbours, which is `p₋` close to `p₊`: the measured tie is this law.

**The projection.** A Gaussian projection is a dense product and is not allowed. The lawful substitute is the pseudo-rotation `H D₃ H D₂ H D₁` (H the Hadamard butterfly, adds and subtracts only; D random sign flips), which is what the cross-polytope LSH paper and YOSO use in place of Gaussian matrices [paper, Andoni et al. 2015; Zeng et al. 2021 appendix]. It is the project's own butterfly with fixed signs. Its guarantee is empirical, not a theorem at finite n.

### 4.2 Bucket collisions: an exponential-shaped kernel with no exponential

Concatenate p sign bits into a bucket id. Two points collide with probability `(1 − θ/π)^p ≤ exp(−pθ/π)` [std; Indyk and Motwani 1998]. With L independent tables, the number of tables in which key j collides with the query is `Binomial(L, (1−θ_j/π)^p)`. So **counting bucket collisions is an unbiased estimate of a kernel that decays exponentially in the angle**, computed by integer equality tests.

This is published as attention. YOSO replaces the softmax weight by the collision indicator `B_ij = 1[f(q_i) = f(k_j)]`, whose mean is `(1 − arccos(⟨q,k⟩)/π)^τ`, and reports GLUE results comparable to a softmax BERT and Long Range Arena results consistent with softmax [paper, Zeng et al. 2021, 2111.09714]. Its training gradient, in the form the authors use, needs only the collision indicators: `∇_Q ≈ [(∇_Y L) Vᵀ ⊙ (τ/2) B] K` (their equation 4), and they report that training with it converges on all tasks [paper]. Limits of that precedent: the surrounding model is a float BERT trained with cross-entropy, and the output is L2-normalised.

*Cost at our sizes [mine, checked].* Gold at 30° from the query, distractors random (90°), N = 4,096: 12-bit buckets leave about one distractor per table; the gold collides with probability `0.833^12 = 0.112`; 27 tables find it with probability 0.96 and return about 27 candidates. That is inside TRUNK-SPEC's 32-candidate and the harness's 64-read limits. Gold at 60°: `0.667^12 = 0.0077`, about 390 tables. So bucket lookup is cheap only for near matches; for far paraphrases the lawful fallback is a linear scan, N popcounts of n/64 words (16k word operations per token at N = 4,096, n = 256).

*Better hash, same idea.* The cross-polytope hash (rotate, take the index and sign of the largest coordinate; integer compares) has `ln(1/p(τ)) = (τ²/(4−τ²))·ln d + O(ln ln d)` at Euclidean distance τ on the sphere and reaches the optimal exponent `ρ = 1/(2c²−1)` [paper, Andoni et al. 2015, Thm 1]. The E8 lattice has been used as the hash cell in place of one-dimensional projections [paper abstract, Jégou et al. 2008]. The project's icosian/E8 geometry is therefore a published family of bucket functions; nobody has measured it as an attention key [mine].

*Charter flags.* (a) A sum-normalised collision count tends to `exp(−pθ/π)/Z` as p grows. A red team could call that a renamed normalised exponential (CHARTER 3.2). The fallback that is certainly lawful: use the counts only as scores and take top-k (3.3). By Prop 1.4 nothing is lost for retrieval. (b) TRUNK-SPEC C3 refuses trained ranking over all positions and allows it inside at most 32 computed candidates. A fixed hash is a declared address function; if the features it hashes are trained, is the address "computed"? I read it as computed (the candidate set is produced by equality, not by ranking), but this needs the architect's ruling.

### 4.3 Polynomial kernels

`K_p(s) = (1 + βs/p)₊^p` converges to `exp(βs)`: for `0 ≤ x ≤ p`, `e^x·(1 − x²/(2p)) ≤ (1 + x/p)^p ≤ e^x` [std, from `u − u²/2 ≤ ln(1+u) ≤ u`]. By Prop 1.5, p = 1 and p = 2 with a data-set threshold are sparsemax and entmax15.

*Crosstalk for an unnormalised soft read [mine].* With random sign codes the normalised overlap of a distractor is about `N(0, 1/n)`, so the expected distractor mass is `N·c_p·n^(−p/2)` with `c_p = E[Z₊^p]` (`c_1 = 0.40`, `c_2 = 0.50`, `c_3 = 0.80`), against a gold weight `ρ^p` at overlap ρ. Mass at most ε needs `N ≤ ε·ρ^p·n^(p/2)/c_p`. At n = 256, ρ = 1, ε = 0.05: N ≤ 2 for p = 1, 26 for p = 2, 256 for p = 3, 2,200 for p = 4. A threshold removes this: `P(overlap > θ) ≤ exp(−nθ²/2)`, which is the Hamming-ball read of sparse distributed memory, and with a data-set threshold it is sparsemax/entmax. Dense associative memories give capacity `∝ n^(p−1)` for pattern stability under a degree-p energy (Krotov and Hopfield 2016 [memory]), a different criterion with the same message: the degree buys capacity polynomially.

*Verdict.* For a hard read the degree is irrelevant (Prop 1.4). For a soft read use a thresholded kernel, which the charter already names. There is no reason to go above entmax15.

### 4.4 Random features for the exponential (Performer)

FAVOR+ writes `exp(⟨x,y⟩) = E[φ(x)ᵀφ(y)]` with `φ(x) = exp(ωᵀx − ‖x‖²/2)/√m` (Rahimi and Recht 2007; Choromanski et al. 2021 [memory]). Three independent reasons it is not the read:

1. The feature map is an exponential and `ωᵀx` is a dense projection: banned by CHARTER 3.2 and 3.3 with no integer or ternary form, because the positivity that makes it work comes from the exponential.
2. Its purpose is a fixed-size state `Σ_j v_j φ(k_j)ᵀ`, to which Thm 3.1 applies: at most m exact bindings in m features.
3. Its variance grows as `exp(‖x+y‖²)/m` relative to the squared kernel value [memory]. Isolation needs `βΔ ≥ ln(N/ε)` (Prop 1.3), which pushes `‖x+y‖²` to order `ln N`, so m must grow polynomially in N.

Integer random features for polynomial kernels exist (random Maclaurin, Kar and Karnick 2012; tensor sketch, Pham and Pagh 2013 [memory]) and meet the same Thm 3.1. With a growing store the kernel can be evaluated exactly per entry, so a feature approximation buys nothing.

### 4.5 Rotor and Clifford inner products

For unit quaternions, `⟨p,q⟩ = Re(p q̄) = cos(ω/2)`, where ω is the rotation angle of `p q̄` [std]. Three facts.

- **As a kernel it is a dot product on S³.** `⟨p,q⟩²` is positive definite and well defined on rotations (invariant under `q → −q`). Over B blocks the product kernel satisfies `Π_b cos(ω_b/2) ≤ exp(−Σ_b ω_b²/8)` for `|ω_b| ≤ π` [std, `cos x ≤ exp(−x²/2)` on `[−π/2, π/2]`], with equality to second order: a Gaussian-shaped kernel on the product of spheres with no exponential. Flag: a product over B blocks is a degree-B polynomial, not a "bounded integer dot product"; the mean over blocks is a dot product and is lawful, and by Prop 1.4 the mean is enough for a hard read.
- **Its real use is binding.** Left multiplication by a unit rotor is an isometry: `⟨r·x, r·y⟩ = ⟨x,y⟩`, and it inverts exactly (`r̄·(r·x) = x`), unlike HRR's approximate inverse. Unbinding with the wrong rotor r' gives overlap `⟨r, r'⟩` per block, which averages to zero with standard deviation `1/(2√B)` over B blocks for independent random rotors [mine]. So rotors give role or offset binding with exact inverse and `O(1/√B)` crosstalk. This is the right operator for composing a multi-token key; it does not select or store.
- **Its quantiser is the project's geometry.** The 120 unit icosians (600-cell vertices) quantise a quaternion to 6.9 bits with worst-case angular error 22.2° [mine: cell circumradius `0.618·√6/4 = 0.378`, `arcsin 0.378`]; the four sign bits of the same block give 4 bits with worst case 60°. Whether the icosian or E8 cell is a better bucket than sign bits at equal bits is a measurable question, unmeasured.

*Verdict.* No rotor kernel changes Prop 1.4 or Thm 4.2. Geometry enters as the binding operator and as the hash cell, not as a new kind of selection.

### 4.6 Bundled keys against scored sets

A multi-token key can be bundled (sum the token codes, take signs) or kept as a set and scored jointly.

*Bundle [mine, checked].* If a query bundle of m' codes shares c tokens with a key bundle of m, the cosine before the sign is `c/√(m·m')` and the bit agreement is about `1 − arccos(c/√(mm'))/π` (simulation gives 0.547, 0.624, 0.642 for (m,c) = (6,1), (3,1), (4,2) against 0.553, 0.608, 0.667 from the formula; the gap is the discreteness of small sums). One shared name among six words gives `p₊ ≈ 0.55`, so by the table about 2,500 bits per key at 4,096. Bundling destroys the margin that an exact name match would have had.

*Simulation of a realistic shape [checked].* Six-token keys (a unique name, one relation word from a pool of 8 shared across keys, four fillers); four-token queries (the name exactly, the relation word with 25% of bits flipped, two unrelated words). Top-1 accuracy of the bundle at N = 16, 128, 768 keys: 35%, 10%, 7% at n = 64; 86%, 53%, 35% at n = 256; 100%, 99%, 97% at n = 1,024. The scored set below is at 100% in all nine cells, n = 64 included.

*Scored set (late interaction).* Keep one code per token; score a sentence by `Σ_{query tokens} max_{tokens in the sentence} s`. This is ColBERT's MaxSim (Khattab and Zaharia 2020 [memory]) in popcount, max and add. The shared name contributes a full exact match (`p₊ = 1`, 17 bits suffice) and every paraphrased word contributes its own partial match. Prop 2.3 is met because the sentence, not the position, is the scored unit. Sentence boundaries are a computed address.

*Verdict.* Do not bundle. Store token codes, score sets. The rotor binding of 4.5 is for order inside a short n-gram key, where all m tokens are expected to match.

## 5. The training signal

**Proposition 5.1 (zero gradient at a sharp pick) [std].** Let z be the scores.

- sparsemax: if `z_g − z_j ≥ 1` for all `j ≠ g` then `sparsemax(z) = e_g`, and the Jacobian on the open set where the inequality is strict is 0. In general `∂p/∂z = diag(1_S) − 1_S 1_Sᵀ/|S|` on the support S (Martins and Astudillo 2016), so the score gradient is the loss gradient centred over the support and zero outside it.
- entmax15: the same with threshold 2; its Jacobian `diag(g) − g gᵀ/Σg`, `g_j = √p_j`, is 0 on a singleton support (Peters et al. 2019).
- top-k: piecewise constant, gradient 0 almost everywhere.

*Proof for sparsemax.* With `τ = z_g − 1`, `(z_j − τ)₊ = (z_j − z_g + 1)₊ = 0` for `j ≠ g` and the weights sum to 1; this is the unique projection. ∎

A read that works picks one entry, so a read that works receives no gradient through any lawful weight, and a read that does not yet work receives gradient only among the entries it already supports. The in-house record (zero WQ/WK gradient on 22,528 coordinates, TRUNK-SPEC E3; "zero with one pick", claude-459/462/468) is this proposition. Softmax differs in exactly one respect: its Jacobian `diag(p) − ppᵀ` is nonzero on every entry, so every wrong candidate is pushed down. That full-support push is what must be supplied separately.

**Proposition 5.2 (the hinge is cross-entropy at zero temperature) [std].** Let `L_β = (1/β)·ln Σ_j exp(β(s_j − s_g + γ·1[j≠g]))`. Then

```
max(0, γ + max_{j≠g} s_j − s_g)  ≤  L_β  ≤  max(0, γ + max_{j≠g} s_j − s_g) + (ln N)/β.
```

*Proof.* Log-sum-exp lies between the maximum and the maximum plus `ln N`. ∎

So the multiclass hinge (Crammer and Singer 2001) is the `β → ∞` limit of softmax cross-entropy with a margin. It needs no exponential, its subgradient is `+1` on violating entries and `−(number of violators)` on the gold (sum form, Weston and Watkins 1999), it is nonzero exactly while `Δ < γ`, and it optimises the quantity Prop 1.4 says matters. It is not a workaround for the charter; it is the limit object.

Published softmax-free embeddings trained this way: Collobert and Weston (2008) trained word embeddings with a pairwise ranking hinge [memory]; Wieting et al. trained paraphrase sentence embeddings with `max(0, δ − cos(g(x₁),g(x₂)) + cos(g(x₁),g(t₁)))` on paraphrase pairs, and word averaging beat the best LSTM by 16.5 Pearson points on 22 out-of-domain similarity sets [paper, 1511.08198]. The second is the closest published result to what this project needs: paraphrase closeness learned by a margin, with a composition (averaging) as simple as ours.

**Sign codes (two lawful routes).**

- *Hinge on Hamming distance with an upper bound.* Norouzi, Fleet and Salakhutdinov train `b(x) = sign(f(x))` under the triplet loss `[d_H(h,h⁺) − d_H(h,h⁻) + 1]₊` by minimising a piecewise-smooth upper bound in the manner of latent structural SVMs; the update is a difference of sign codes times the input. kNN on the learned codes: MNIST error 2.44% (linear, 128 bits) and 1.27% (two-layer, 128 bits) against 2.89% for Euclidean 3NN; CIFAR-10 accuracy 75.1 to 77.9% at 64 to 512 bits against 59.3% for Euclidean 3NN [paper, NIPS 2012, Tables 1 and 2]. No softmax anywhere. This is the published basis for trained sign keys.
- *Straight-through estimator.* Treat `∂sign(u)/∂u` as 1 on `|u| ≤ c` (Bengio et al. 2013; Hubara et al. 2016 [memory]); the coarse gradient is positively correlated with the population gradient in the analysed two-layer case (Yin et al. 2019 [memory]). With the hinge this is an integer perceptron step: for a violating triple (query a, gold k, wrong k'), `u(a) += c(k) − c(k')`, `u(k) += c(a)`, `u(k') −= c(a)`.

*Train on angle, serve on bits.* If training reaches an angular margin `θ(q,k_g) ≤ θ₁ < θ₂ ≤ θ(q,k_j)`, then n sign bits of a pseudo-rotation serve it with error at most `(N−1)·exp(−n(θ₂−θ₁)²/(2π²))` (Thm 4.2 with `δ = (θ₂−θ₁)/π`).

**The label.** The pointer label is free in language modelling: the positive set at step t is `P_t = {j : x_{j+1} = x_{t+1}}`. The hinge takes the best-scoring positive against all non-positives (a latent-positive hinge; Yu and Joachims 2009 [memory]). Two known hazards [mine]: frequent target tokens make almost every position a positive, so the loss must be restricted to targets that are rare in the context; and the latent choice makes the objective non-convex, so a bad start can lock onto a wrong positive.

## 6. The trunk property and its test

The read's maps act on trunk features `h`. For the allowed read family (per-coordinate masks and weights, butterflies, sign) the following bounds what a read can extract.

**Theorem 6.1 (paraphrase information) [mine, Hoeffding].** Let coordinate i of the query code agree with the gold key's with probability `p₊,i` and with a distractor's with probability `p₋,i`, independently across i; `δ_i = p₊,i − p₋,i`. For the weighted Hamming score with weights `w_i`, top-1 fails with probability at most `(N−1)·exp(−(Σ w_i δ_i)²/(2 Σ w_i²))`, minimised at `w ∝ δ`, where it equals

```
(N−1)·exp(−J/2),      J = Σ_i δ_i².
```

J is what the representation offers the read. It is additive over independent coordinates, zero for coordinates that do not distinguish paraphrase from non-paraphrase, and the best read in the family reaches it by weighting, not by creating it. The table in 4.1 gives the J actually needed for 95%: about 4.3, 5.7 and 7.2 at N = 64, 512 and 4,096.

**What must come from the trunk, and what from the read.**

| Requirement | Source | Why |
|---|---|---|
| Lexical closeness (work, job, employed share bits) | representation: counted or margin-trained token codes | Prop 2.2: needs E1, E2 or E3; no read creates it |
| Binding across the sentence | composition: layers, a first read, or a scored set (4.6) | Prop 2.3 |
| Exact identity of names | token codes, uncompressed | 4.6: bundling destroys it |
| Metric (which coordinates count) | read: masks and weights, trained by hinge | Thm 6.1 |
| Sharp selection and unmixed transport | read: top-1 over a store | Prop 1.4, Thm 3.1 |

**Test T1 (paraphrase information census), a few CPU minutes, no training of the model.**

1. Input: pairs (question span, statement span) labelled same-fact or different-fact, from unsealed data with several wordings per fact, split by wording so the test wordings are unseen. A code function under test: frozen trunk frames, pooled frames, or counted token codes.
2. On the fitting split estimate `δ̂_i` per coordinate by counting. On the test split, score each query against its gold and its in-context distractors with weights `δ̂_i` (per-coordinate integer operations only; no bilinear form).
3. Report `Ĵ`, the fraction of test queries with positive margin, and the overdispersion `κ = Var(score gap) / (independent-bit variance)`, so `J_eff = Ĵ/κ`.
4. Rule: the representation is admitted to a read only if `J_eff` clears the 4.1 requirement for the intended N and the positive-margin fraction clears the bar set by the harness. Otherwise no read is trained on it.

T1 has in effect been run on the current trunk and failed (negative 2). Its use from here is as the gate on any new key source before any read is built on it.

## 7. Harness specs

Each fills the survey's admission test (section 6 there). All are CPU minutes, integer, no softmax, no dense layer. Sent to the harness thread; that thread owns the ORDER, the bars and the red team.

### H-A. Bit-law calibration, and bundle against scored set

- **Basis.** Charikar 2002; Thm 4.2; ColBERT MaxSim. Reproduces F1 to F4; F5 by scored set; F6 none (nothing trained).
- **Cell 1 (planted agreement).** RECALL with a per-entry store of n-bit random key codes; the query code is the key's with each bit flipped with probability f. Sweep `f ∈ {0, 0.10, 0.25, 0.333, 0.40}`, `n ∈ {64, 256, 1024}`, lengths 64/512/4096 (N = stored pairs).
- **Prediction [checked, exact binomial].** Accuracy at N = 16 / 128 / 768 stored pairs (lengths 64 / 512 / 4,096):

| f | n = 64 | n = 256 | n = 1,024 |
|---|---|---|---|
| 0 and 0.10 | 100 / 100 / 100 | 100 / 100 / 100 | 100 / 100 / 100 |
| 0.25 | 98 / 91 / **79** | 100 / 100 / 100 | 100 / 100 / 100 |
| 0.333 | **78 / 50 / 29** | 100 / 99 / 98 | 100 / 100 / 100 |
| 0.40 | **42 / 15 / 5** | **89 / 70 / 50** | 100 / 100 / 100 |

- **Cell 2 (multi-token keys).** The shape simulated in 4.6: six-token keys (unique name, one of 8 shared relation words, four fillers), four-token queries (name exact, relation word at f = 0.25, two unrelated words). Arm B bundles each key and each query into one n-bit code; arm S keeps token codes and scores sets.
- **Prediction [checked, simulation].** Arm S: 100% in every cell from n = 64. Arm B: fails at n = 64 and n = 256 at every length (86 / 53 / 35% at 256), passes at n = 1,024 (100 / 99 / 97%).
- **What a miss means.** If cell 1 misses its predictions the bit law is wrong for this hash and every size in this page is void. If arm B passes at n = 256, 4.6 is wrong.

### H-B. Counted codes carry distributional paraphrase (E2), with a stated limit

- **Basis.** Random indexing (Kanerva et al. 2000; Sahlgren 2005; TOEFL 64.5 to 72% against chance 25%, READ-SURVEY); Charikar 2002. Reproduces F1 to F4 and the E2 part of F6.
- **Setup.** ALIAS, with the alias map never shown in a query. Before the episodes, a pre-stream in which each key and its alias occur T times each, every occurrence next to one context token drawn uniformly from that pair's own set of S context tokens (sets disjoint across pairs; the pre-stream generator has its own seed and shares nothing with the code hash). Token code: sign of the sum of fixed random n-bit codes of the context tokens it was counted with. Integer counts only. Read as in H-A cell 1.
- **Prediction [mine, checked].** Two empirical count vectors from the same context distribution have cosine about `1/(1 + S/T)`, so `p₊ = 1 − arccos(1/(1+S/T))/π`. At N = 768:

| T/S | cosine | `p₊` | bits for 95% | n = 256 | n = 1,024 |
|---|---|---|---|---|---|
| 3 | 0.75 | 0.770 | 79 | pass (100%) | pass |
| 1 | 0.50 | 0.667 | 216 | pass (98%) | pass |
| 1/3 | 0.25 | 0.580 | 941 | **fail (27%)** | pass (97%) |
| 1/8 | 0.11 | 0.535 | 4,839 | **fail (2%)** | **fail (19%)** |

- **Controls.** Aliases with no pre-stream occurrences: chance (Prop 2.2). Context sets shared between pairs raise `p₋` and must lower accuracy as Thm 4.2 says.
- **What it does not show.** That real text has T/S near 1 for the words that matter. Published synonym accuracy of 64.5 to 72% says many word pairs sit in the bottom rows. A pass here licenses T1 on real wordings with counted codes, not a model.

### H-C. Hinge-trained sign keys against the sparsemax-only control (E1)

- **Basis.** Norouzi et al. 2012; Prop 5.1; Prop 5.2. Reproduces F1 to F4 and the E1 part of F6.
- **Setup.** ALIAS. One integer vector `u(t)` per token, code `sign(u(t))`, n = 256, random start. Arm H: the perceptron step of section 5 on the pointer label, top-1 read. Arm Z (control): the same codes and store, trained only through an integer sparsemax read's output loss, no hinge. Arm H2: arm H started from H-B's counted codes.
- **Prediction [mine].** Arm H reaches 95% on seen aliases at all three lengths within the existing training budget (about 20 presentations per alias). Arm Z stays at chance on aliases, because a one-entry support passes no score gradient. Held-out aliases with no pre-stream: chance in every arm. Held-out aliases with pre-stream at T/S = 1: arm H at chance, arm H2 at the H-B rate or better.
- **What a miss means.** Arm H failing on seen aliases: hinge-trained sign codes do not train in this integer form, the trained-key line closes, and only counted codes remain. Arm Z learning: Prop 5.1 does not describe the in-house failure and the diagnosis in this page is wrong.
- **Charter note.** In a model, arm H's ranking must sit inside a computed candidate set of at most 32 (TRUNK-SPEC C3); 4.2 gives one, pending the ruling flagged there.

## 8. Open problems

1. **Choosing the answer token inside a matched sentence.** Scored sets select the sentence. Which token is the value ("Initech", not "at") is a second, relation-dependent selection. Nothing above derives it. The in-house record says a cursor works once the first token is found (pointer 94.5 to 97% with positions given).
2. **Paraphrase by inference** ("Who pays Bob?" for "Bob is employed at Initech") has no E1, E2 or E3 route at the token level and is outside everything here. Small softmax models fail it too (about 30% on fuzzy recall, READ-SURVEY).
3. **Effective bits of real codes.** κ in T1 is unknown for counted and for trained codes. If κ is 10, every bit count above is ten times too small.
4. **Does the hinge train integer butterfly maps**, as opposed to free per-token vectors? H-C tests the easy case only.
5. **Hard negatives in real dialogue.** Facts about the same person share the name; facts of the same kind share the relation words. `p₋` is then well above 1/2 and Thm 4.2's δ shrinks. The table's second block (40 and 191 bits) is the mild case.
6. **If H-B passes and T1 on real wordings fails**, the conclusion is that unseen-wording recall needs E1 at corpus scale: token codes trained by a margin over a large paraphrase-bearing corpus. That is a training run with a known published analogue (Wieting et al.) and is the unit the rule "no corpus training until a read passes" would then have to weigh.

## Sources

Verified this session (search excerpts of the papers): Zeng et al., You Only Sample (Almost) Once, ICML 2021, arXiv 2111.09714. Norouzi, Fleet and Salakhutdinov, Hamming Distance Metric Learning, NIPS 2012. Wieting, Bansal, Gimpel and Livescu, Towards Universal Paraphrastic Sentence Embeddings, ICLR 2016, arXiv 1511.08198. Sanford, Hsu and Telgarsky, One-layer transformers fail to solve the induction heads task, arXiv 2408.14332. Andoni, Indyk, Laarhoven, Razenshteyn and Schmidt, Practical and Optimal LSH for Angular Distance, NIPS 2015. Jégou, Amsaleg, Schmid and Gros, Query adaptative locality sensitive hashing, ICASSP 2008 (abstract).

Standard results, proofs given or sketched above: Nadaraya 1964 and Watson 1964 (kernel regression); Hoeffding 1963; Goemans and Williamson 1995 and Charikar 2002 (random hyperplane rounding); Indyk and Motwani 1998 (LSH amplification); Martins and Astudillo 2016, arXiv 1602.02068 (sparsemax); Peters, Niculae and Martins 2019, arXiv 1905.05702 (entmax); Crammer and Singer 2001 and Weston and Watkins 1999 (multiclass hinge).

From memory, not fetched: Tsai et al. 2019, arXiv 1908.11775. Silverman, Density Estimation, 1986. Harris 1954. Plate 1995. Krotov and Hopfield, arXiv 1606.01164. Rahimi and Recht 2007. Choromanski et al., Performer, arXiv 2009.14794. Kar and Karnick 2012. Pham and Pagh 2013. Khattab and Zaharia, ColBERT, arXiv 2004.12832. Collobert and Weston 2008. Bengio, Léonard and Courville 2013. Hubara et al. 2016. Yin et al., arXiv 1903.05662. Yu and Joachims 2009.

In-repo: `docs/program/READ-SURVEY.md` (PR #4614), `docs/loop/tasks/m2-train-grounded-replies/claude-524/REPORT.md` (PR #4612), [TRUNK-SPEC.md](TRUNK-SPEC.md) (E2, E3, C3), CHARTER 3.2 and 3.3, [POSTMORTEM-M2.md](POSTMORTEM-M2.md).
