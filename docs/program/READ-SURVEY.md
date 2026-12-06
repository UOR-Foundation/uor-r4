# Long-range read: what attention computes, what is published without softmax, what to race (6 Dec 2026)

**In one paragraph.** This page answers Casey's question of 6 Dec 18:02Z ("have you even looked at other research") for the one missing piece of the working chat model: a read that carries a prompt and earlier facts past about four tokens. It trains nothing and moves no headline (**M2 blind 21/128, bar 52/128, not moved**). It states what attention computes as six separable functions, checks each published softmax-free or matmul-free mixer against them with the numbers its own paper reports, translates the survivors into integer operations CHARTER 3.3 allows, kills the ones that need a banned operation or do not retrieve by content, and hands four harness-ready designs to the chief architect's synthetic harness (claude-524). It is a proposal, not a rule source.

Claim labels used below: **[paper]** a number or statement read from the cited paper this session; **[abstract]** only the abstract was read, no number extracted; **[memory]** cited from memory, not fetched this session; **[mine]** my derivation or translation, measured nowhere.

## 0. Negatives first

1. **No published softmax-free mixer has a measured result on the cell we fail: recall when the question names the fact in words it has never been paired with.** The nearest published test (MAD "fuzzy recall") is failed by every small model, softmax included: Transformer 29.8%, DeltaNet 35.7%, Mamba 6.7%, Hyena 7.9% [paper, 2406.06484 Table 2]. So the literature does not hand us a read that closes the gap. It says the gap is in **how keys are formed**, not in the read arithmetic.
2. **Exact-key recall without softmax is not news and not ours.** Zoology shows by construction that attention "even without soft-max" does multi-query recall with a width that does not grow with context [paper, 2312.04927 Prop 4.3]; hard uniform "n-gram heads" with no softmax bring RetNet and GLA level with a transformer on in-context n-gram tasks [paper, 2401.12973]. The harness's R1 pass on exact keys (claude-524) reproduces a known result.
3. **Every integer translation in section 4 is mine and unmeasured.** No paper reports DeltaNet with sign keys and shift normalisation, or a Hamming read trained with a hinge instead of a teacher. Two published warnings apply: ternarising attention's query and key maps "failed to converge" in the MatMul-free LM [paper, 2406.02528 Fig. 4], and the one binarised-key attention that works (HAD) is distilled from a softmax teacher [abstract, 2502.01770], which CHARTER 3.10 forbids.
4. **The repo had already listed about half of these mechanisms once** (`docs/research/reviews/pi-review-2026-11-16/C-external.md`, every entry marked "from memory", no recall numbers; it has no DeltaNet, Zoology, Based, linear attention or n-gram heads) and cites MQAR in 27 files. What was missing was not a list. No candidate was ever required to say which function of attention it reproduces and what its published recall number is before it was built. Section 6 is that requirement.
5. **The one new route to unseen wordings found here is weak by its own published numbers.** Random-indexing word codes built by counting reach 64.5 to 72% on a four-choice synonym test where chance is 25% [paper, Sahlgren 2005; Karlgren and Sahlgren 2001]. That is far from a 95% bar, it is word-level, and nobody has measured it as an attention key.
6. Not done: Schlegel et al.'s VSA capacity tables, Gated DeltaNet's recall table and the Krotov-Hopfield capacity statement were not re-read (abstract or memory only). arXiv's API is blocked from this container; papers were read through a search connector.

## 1. What attention computes

One head computes `out_i = sum_j w_ij * v_j`, with `w_ij = softmax_j(q_i . k_j)` over all earlier positions. Six separate things happen, and softmax is one implementation of only F2.

| | Function | What it buys | Evidence |
|---|---|---|---|
| F1 | **Content addressing.** The position read is chosen by comparing a query with every stored key; it depends on the input, not on distance. | Retrieval at any distance. | 82% of the perplexity gap between gated convolutions and attention is associative recall [paper, 2312.04927]. |
| F2 | **Sharp selection.** Distractors contribute about zero however many there are. | Noise does not grow with context length N. | Softmax with inverse temperature 10 to 25 behaves like a Hamming-radius read of radius 5 to 15 on 64-bit codes [paper, 2111.05498]. |
| F3 | **Unmixed transport.** The selected value arrives intact. | Verbatim copy of names and numbers. | A 2-layer transformer copies strings of exponential length; state-space models need state at least `L log D` bits [paper, 2402.01032]. |
| F4 | **A store that grows.** Every position keeps its own key and value. | Capacity scales with N. | Any recurrent model needs Omega(N) bits of state for multi-query recall [paper, 2402.18668 Thm 3.1]. |
| F5 | **Keys built by composition.** Layers below build each key from several tokens (the induction head keys on "the token before me"). | Matching on context, not on one token. | Induction heads [2209.11895]; learned n-gram heads [paper, 2401.12973]. |
| F6 | **Learnable addressing.** Every candidate above zero weight receives gradient, and query and key maps are trained jointly. | Keys for wordings nobody hand-wrote. | The in-house failure list below. |

## 2. Which functions the in-house reads lacked

Sources are the unit REPORTs summarised in TRUNK-SPEC E3 and E4; numbers are theirs.

| Read | F1 | F2 | F3 | F4 | F5 | F6 | What failed |
|---|---|---|---|---|---|---|---|
| kv-ptr (claude-459/462/468) | yes | yes | partly | yes | **no** | **no** | Keys and queries are single current-step frames of a two-token trunk. No pointer label; the sparsemax gradient is centred over the support, so it is zero with one pick. |
| Averaged-frame keys (claude-491/492) | yes | **no** | **no** | yes | partly | none (parameter-free) | Neighbouring keys share 5 of 6 frames (claude-493 ORDER) and tie with gold (15/24 served, claude-492); the head copy gate at about 13% is applied twice (claude-494, TRUNK-SPEC E4). |
| Slot addressing (claude-495 to 504) | yes | yes | yes | yes | **no** | **no** | The name-end could not be located (probe precision under 51%, TRUNK-SPEC E3); with true positions 97 to 98%. |
| Session rows (claude-509 to 513, harness R1) | yes | yes | yes | yes | exact only | not needed | Exact repeats reach the told value's first token in 34% of replies; a paraphrased question shares no anchor. |
| Zero-layer context rows (claude-521) | **no** | n/a | n/a | **no** | last 4 tokens | yes | One identical reply to all 8 everyday prompts. |
| Recurrent state rows (harness R3) | **no** | n/a | n/a | **no** | n/a | yes | 0% on every task at every length. |

**READING.** Two patterns. Where the address was computed (F5 by rule) the read worked and did not generalise; where it was learned, F6 was broken by construction (no label, zero gradient with one pick, keys from one frame). None of the failures is a failure of softmax-free selection as such.

## 3. Survey

"Banned" means against CHARTER 3.2 (squashing functions) and 3.3 (matmul, as amended by D94): no softmax, sigmoid, tanh, softplus, exp-normalisation or table forms of them, no dense MLP, no matrix product or tensor cores.

| Mechanism | Reproduces | Measured recall | Needs that is banned | Verdict |
|---|---|---|---|---|
| Linear attention (2006.16236), RetNet (2307.08621), GLA (2312.06635) | F1 weakly; not F2, not F4 | SWDE at 340M: Transformer++ 42.2, RetNet 13.3, GLA 18.6 to 24.0 [paper, 2406.06484]. Additive memory collides once pairs exceed key width. | exp decay or sigmoid gates, dense projections | **Kill** as the read. |
| Mamba (2312.00752), Hyena (2302.10866), H3, RWKV-4 | none of F1 to F4 at fixed width | Need width at least N for more than 90% MQAR; attention passes all lengths at width 64. 70M attention beats 1.4B Hyena on the recall slice (2.41 against 3.43 perplexity) [paper, 2312.04927]. Pythia 410M beats Mamba 2.8B on phone-book lookup from 70 entries [paper, 2402.01032]. | softplus, SiLU, sigmoid | **Kill.** This is harness R3's result, published. |
| MatMul-free LM, MLGRU (2406.02528) | none; diagonal recurrence | No recall or copy test in the paper; it concedes recurrent LMs are limited on retrieval. Zero-shot average 40.3 against 41.1 at 370M. | sigmoid, SiLU | **Kill** as the read. Useful only as proof ternary weights train. |
| BitNet b1.58 (2402.17764) | all six | n/a | keeps softmax attention | Not a mixer. |
| DeltaNet (2406.06484) | F1, F2 by error-correcting overwrite, F3; F4 only up to key width | MQAR at length 512 with 64 pairs: perfect at widths 64 to 512. MAD in-context recall 100 (Transformer 94.1), selective copy 100, fuzzy recall 35.7. Real text at 340M: SWDE 26.4 against 42.2; at 1.3B 49.5 against 66.6. "Poorer state size scalability." | sigmoid for the write strength, SiLU and L2 norm on keys, dense projections | **Translate** (4.3). |
| RWKV-7 (2503.14456) | as DeltaNet, with a decay | MQAR: state 8,192 entries passes 16 pairs at length 256, 72.93% at 256 pairs at length 2,048; state 65,536 passes 256 pairs at 2,048. About 256 state entries per pair for 99% [mine, from their Table 6]. | sigmoid, exp, softplus | Folded into 4.3; its table is the capacity prediction. |
| Gated DeltaNet (2412.06464), Titans (2501.00663) | as DeltaNet | Gated DeltaNet reports gains over Mamba2 and DeltaNet on retrieval [abstract]. | sigmoid gates; Titans uses an MLP as the memory | Nothing to add beyond 4.3. Titans **killed**. |
| Based (2402.18668) | F1, F2 through the Taylor kernel `1 + q.k + (q.k)^2/2` (no exp), F4 only through a softmax window | Beats Mamba by 10.36 points on recall-heavy tasks; a softmax window of 64 to 128 recovers 90.8% of full attention's recall. | softmax window, tensor cores | **Kill as is.** The polynomial kernel is kept (4.2). |
| Attention without softmax (Zoology Prop 4.3; ReLU attention 2309.08586) | F1 to F4, F6 | A construction for MQAR; ReLU attention scaled by 1/length approaches softmax quality on vision [abstract]. | nothing, if the maps are not dense | **Translate** (4.2). |
| Dense associative memory, rectified polynomial (Krotov and Hopfield 1606.01164 [memory]); modern Hopfield (2008.02217); sparse Hopfield (2309.12673, 2402.13725) | F1, F2, F3 | Capacity grows as a power of width with the polynomial degree [memory]. Sparse variants keep exponential capacity with exact retrieval under a margin [abstract]. | the modern form is softmax; the rectified polynomial form is not | **Translate** (4.2). |
| Sparse distributed memory (Kanerva 1988; 2111.05498) | F1, F2 by Hamming radius, F3 by majority, F4 by hard locations | Softmax attention's learned temperatures match SDM's optimal radii (5, 11, 15 of 64 bits) [paper]. No language benchmark. | nothing. The circle-intersection weight table would be a table form of a normalised exponential, so only the threshold form is lawful. | **Translate** (4.1). |
| Hamming attention, HAD (2502.01770) | F1 to F4 with binary keys | 1.78% loss on GLUE, 2.5% on ImageNet [abstract; these two figures are quoted from the abstract, nothing else was read]. | distilled from a softmax teacher; softmax kept | **Kill as is.** Shows binary keys suffice for the read. |
| VSA / HRR binding (Plate 1995 [memory]; 2001.11797; 2111.06077; XOR binding as geometric product cs/0610075, 0710.2611) | F5 (binding and bundling); as a memory, not F2 or F4 | A bundle holds a number of items linear in its width with no sharpening; harness R2 at 2^12 cells measured this (COPY 9% at 4,096). | nothing | **Kill as the memory, keep as the key constructor** (4.1). Hrrformer (2305.19534) keeps softmax: killed. |
| Random indexing (Kanerva et al. 2000; Sahlgren 2005) with permutations for order (Sahlgren, Holst, Kanerva 2008) and sign codes (Charikar 2002) | F5 and the part of F6 that makes similar words have similar keys | TOEFL synonyms 64.5 to 67%, 72% with stemming, against LSA 64.4% [paper]. Sign-code agreement probability is `1 - angle/pi` [paper]. | nothing: sparse ternary adds, counting, sign | **Translate** (4.1, code source K2). |
| n-gram heads (2401.12973); n-gram hashing copy (2402.01032); infini-gram (2401.17377) | F1 to F5 for exact matches | Adding hard 1, 2, 3-gram heads: RetNet accuracy .800 to .940, GLA .526 to .946, Transformer .926; perplexity 16.55 to 15.86 on SlimPajama at 340M. Selecting exact repeated bigrams closes 85% of the recall gap at 360M [paper, 2312.04927]. | nothing | **This is harness R1.** Baseline arm (4.4). |
| Sparse or hashed lookup: Reformer LSH (2001.04451), product keys (1907.05242), sparsemax (1602.02068) | F2 at lower cost | Product-key memory already measured here: does not scale (claude-505). | Reformer keeps softmax inside buckets | Cost device for 4.1 only. |
| Clifford / geometric algebra networks, GATr (2305.18415) | none specific to recall | No recall benchmark. | keeps dot-product softmax attention | **Kill** as the read. Geometric products stay as the binding operator. |
| Rotary positions (2104.09864) against hard relative masks | F5 by offset | Trained to length 50, Hard-ALiBi generalises to 1,000; rotary generalises worst [paper, 2402.01032]. | none | Use hard offset masks or per-offset rotors inside a key, not phase rotation over the whole context. |

## 4. Translations into allowed integer operations

### 4.1 Hamming read over a growing store, keys bound by rotors (rank 1)

Source: SDM threshold read, binary spatter codes, HAD's read arithmetic, permutation binding. Closes F1 to F5 and the measured neighbour-tie.

- **Token code** `c(t)` in {+1, -1}^n, n = 256 (four 64-bit words). Code source is the experimental variable:
  - **K1 random** (fixed hash of the token id). Exact matching only; equals R1 with graded partial matches.
  - **K2 counted**: random-indexing vector of the token (sum of sparse ternary index vectors of its neighbours within a window, offsets bound by rotation), then sign. Built by counting over a pre-stream, no gradient. Tokens used in the same contexts get codes close in Hamming distance.
  - **K3 trained**: codes moved by a pointer hinge on the Hamming score with a straight-through sign. Flagged by negative 3; runs only if K2 fails and the architect wants it.
- **Key** at position j: `k_j = sign( sum_{o=0..m-1} rot^o( c(x_{j-o}) ) )`, m from 1 to 4, `rot` a fixed bit rotation (a permutation, the binary rotor). Ties broken by a fixed random word. Binding each offset with a different rotation makes neighbouring keys nearly orthogonal, which the averaged-frame keys were not.
- **Store**: one entry per position `(k_j, x_{j+1})`, position implicit by index: 34 bytes per token, 139 KB at 4,096.
- **Query**: the same function at the current position, or over the question span.
- **Score** `s_j = n - 2*popcount(q XOR k_j)`. XOR and popcount only.
- **Select**: top-1 by score. Fire only if `s_top >= theta` and the best entry with a different value is at least `delta` below; otherwise answer "not told". A multi-token answer advances a cursor from the selected position.
- **Trainable parts**: none for K1 and K2 (theta and delta fitted on a tuning split). The gate label is the free local one, "pointed token equals next token".
- **Cost per token**: N popcounts of four words; about 16k word operations at 4,096. Beyond that, bucket by a few key bits (LSH) or use SDM hard locations.
- **Prediction [mine]**: with K1 (independent random codes) distractors score at most about `4.1*sqrt(n)` = 66 of 256 at N = 4,096; an exact match scores 256; a key sharing 2 of 3 tokens at the same offsets scores about 128. Exact-key tasks pass at all three lengths. With K2 the bound does not hold: similar contexts are correlated on purpose, so distractors can score well above 66, and a paraphrased key passes only if its codes agree with the gold key on more bits than the best wrong key.
- **Kill**: K2 below the bar on unseen wordings while K1 passes exact keys means counted codes do not carry paraphrase; do not tune n or the window, report it.

### 4.2 Rectified-polynomial integer attention (rank 2)

Source: Zoology Prop 4.3, dense associative memory, Based's Taylor kernel, ReLU attention. Repairs F6 on the incumbent trained read (claude-485 Path A).

- Query `q_i` and keys `k_j`: integer vectors from the existing butterfly maps, RMS-normalised (claude-480 measured key norms 1.23 to 1.35x apart and normalising flipped 85 of 365 failing rows, which [POSTMORTEM-M2](POSTMORTEM-M2.md) calls a weak positive on a spent panel; Bricken and Pehlevan's equivalence needs normalised keys).
- Score `s_ij` = bounded integer dot (D94). Weight `w_ij = relu(s_ij - theta)^p`, p = 2. Output `sum_j w_ij * v_j >> shift`, **unnormalised**; at decode take top-1.
- **Training**: a hinge on the scores (gold entry above every other by a margin) plus the head loss. Every violating candidate gets gradient and every candidate above theta gets a nonzero polynomial gradient. This is the difference from sparsemax, whose gradient vanished with one pick.
- **Charter flags**: three, and all need the coordinator's reading before this runs. (a) CHARTER 3.3 lists the weights a D94 dot-product read may use as exact integer sparsemax, entmax15 or top-k. The fixed-threshold unnormalised polynomial is not on that list. Its lawful neighbour is entmax15, `relu(s/2 - tau)^2` with tau set so the weights sum to one; entmax15, like sparsemax, has zero gradient when one entry is in the support, so the hinge on scores has to carry the learning either way. (b) [TRUNK-SPEC](TRUNK-SPEC.md) C3 refuses a read whose top-k is taken over trained scores of all positions. This design, and K3 in 4.1, are exactly that; inside C3 they may only rank at most 32 candidates produced by a computed address (4.1 with K1 or 4.4 as the candidate generator). (c) The polynomial is not a squashing function under CHARTER 3.2.
- **Cost**: N integer dots of width d per token; the dearest design here.
- **Prediction [mine]**: passes exact-key tasks at 64 and 512 if it trains at all; at 4,096 the unnormalised sum of distractors above theta is the risk. On unseen wordings there is no published reason to expect more than the softmax reference.
- **Kill**: fails COPY at 64 after the same step budget as the softmax reference: learned integer keys are not trainable here and the line closes.

### 4.3 Sign-key integer delta memory (rank 3)

Source: DeltaNet, RWKV-7, fast weight programmers (2102.11174). Constant state; the only design whose published form passes MQAR with a fixed-size state.

- State `S`: `d_v x d_k` integers. Keys in {+1, -1}^{d_k} with d_k a power of two, so normalising by `k.k = d_k` is a shift.
- **Write**: `e = v - ((S k) >> log2 d_k)`; `S += e (outer) k`. Adds and subtracts only. This is the projection `I - k k^T / d_k` (write strength 1), exact up to the rounding of the shift; strength 2 is a Householder reflection, a Clifford reflection whose products are rotors.
- **Read**: `(S q) >> log2 d_k`, then nearest value code by Hamming distance.
- **Charter flag**: `S k` is `d_v` bounded integer dots against in-context state. My reading is that D94 covers it; it is not a product of two weight matrices.
- **Cost**: `2 * d_v * d_k` adds per token.
- **Prediction [mine, from RWKV-7's Table 6]**: about 256 state entries per stored pair for 99%, so a square state of side d holds about `d^2/256` pairs: 16 pairs at d = 64, 64 at d = 128, 256 at d = 256, 1,024 at d = 512, 4,096 at d = 1,024. Whether a harness cell passes depends on its number of pairs, not its length. If every token is a binding (COPY), length 64 needs d = 128, length 512 needs d of about 362, and length 4,096 needs d of about 1,024. COPY at 4,096 fails by the Omega(N) bound unless the state is sized like a store.
- **Kill**: fails RECALL at 64 with d_k = 256: the sign-key translation loses the published behaviour.

### 4.4 Exact n-gram match rows (baseline arm, already R1)

Hard uniform read over positions whose preceding n tokens equal the current n. Published as n-gram heads. Zero recall on unseen wordings by construction. It stays in every race as the floor any other design must beat, and as the exact-match half of a hybrid.

### 4.5 No translation exists

Diagonal recurrences (Mamba, MLGRU, RetNet, Hyena): their failure is F4, not the squashing gate, so an integer form inherits it. Titans: the memory is a dense MLP. Performer-style random features: the feature map is an exponential. Softmax-window hybrids (Based, DeltaNet hybrids): the window is the banned part and it carries the recall.

## 5. Red team of the shortlist

| Attack | 4.1 Hamming | 4.2 Polynomial | 4.3 Delta | 4.4 Rows |
|---|---|---|---|---|
| Secret softmax or squashing? | No. Top-1 and thresholds. | No squashing; weight form must be entmax15 or top-k to sit inside CHARTER 3.3 (see 4.2 flags). | No. Write strength fixed at 1 or 2 instead of a sigmoid. | No. |
| Secret matrix product? | No. | Bounded dots, D94; over at most 32 computed candidates to satisfy TRUNK-SPEC C3. | `S k`: flagged. | No. |
| Retrieves by content (F1)? | Yes. | Yes. | Yes, up to capacity. | Yes, exact only. |
| Grows with context (F4)? | Yes. | Yes. | **No.** | Yes. |
| Does anything in it learn where to look (F6)? | K1 no; K2 by counting; K3 by gradient, unproven. | Yes, unproven in integers. | Keys from the same code sources. | No. |
| Published number on unseen wordings? | **None.** | **None** (softmax itself 29.8%). | 35.7%. | Zero by construction. |
| What would make a pass meaningless? | Synthetic aliases generated by the same rule the codes are counted from. The alias generator must not share the counter's window or seed. | A bar softmax also fails, read as the design's failure. | State sized up until it is a store. | n/a |

Killed during this pass: the SDM circle-intersection weight table (a table form of a normalised exponential); a bundled HRR memory as the store; any use of a softmax teacher to train binary keys.

## 6. Admission test for any future read candidate

A design enters the harness only with these five lines filled in, and a red-team reviewer checks them before any code:

1. The published mechanism it comes from, with the paper's recall number at a stated state size, or the words "no published basis".
2. Which of F1 to F6 it reproduces, and for each one it does not, what else in the model supplies it.
3. Every operation in the published form that CHARTER 3.3 bans, and the replacement.
4. Whether its store grows with context; if not, its capacity in pairs per state entry.
5. The harness cell it is predicted to fail.

## 7. Requests to the harness (stage 2)

1. **Run the off-path softmax reference on the unseen-wording cell before fixing its bar.** Published small transformers score about 30% on fuzzy recall. A 95% bar that softmax also fails would be an instrument that cannot pass (CHARTER 4.2).
2. Race K1 against K2 inside 4.1 on the same store and read, so the result isolates the key codes.
3. Train at short length and test at 4,096; use hard offset masks or per-offset rotors, not rotary phases over the context.
4. Report recall against state bytes for every design, in RWKV-7's table form.
5. Keep 4.4 as the floor in every table.

## 8. What this does not show

No design here has been run. The paraphrase cell has no published softmax-free result and one weak published route (K2). If K2 and 4.2 both fail that cell while the softmax reference passes it, the honest reading is that softmax-free learned addressing is the open research problem of this project, not an engineering gap, and the working model would have to get unseen wordings from somewhere other than the read (for instance layers that rewrite the question into the stated wording before an exact read).

## Sources

Read this session, numbers quoted: Arora et al., Zoology, arXiv 2312.04927. Arora et al., Based, 2402.18668. Yang et al., DeltaNet, 2406.06484. Jelassi et al., Repeat After Me, 2402.01032. Peng et al., RWKV-7, 2503.14456. Zhu et al., MatMul-free LM, 2406.02528. Bricken and Pehlevan, Attention Approximates Sparse Distributed Memory, 2111.05498. Akyurek et al., In-Context Language Learning, 2401.12973. Sahlgren, An Introduction to Random Indexing, 2005. Karlgren and Sahlgren, From Words to Understanding, 2001. Kanerva, Kristoferson and Holst, Random Indexing of Text Samples for Latent Semantic Analysis, CogSci 2000. Charikar, Similarity Estimation Techniques from Rounding Algorithms, STOC 2002.

Abstract only: Horton et al., HAD, 2502.01770. Schlegel et al., A Comparison of Vector Symbolic Architectures, 2001.11797. Kleyko et al., HDC/VSA survey, 2111.06077. Aerts et al., 0710.2611 and cs/0610075. Yang et al., Gated DeltaNet, 2412.06464. Schlag et al., 2102.11174. Hu et al., 2309.12673. Santos et al., 2402.13725. Ramsauer et al., 2008.02217. Wortsman et al., 2309.08586. Alam et al., Hrrformer, 2305.19534. Brehmer et al., GATr, 2305.18415. Kitaev et al., Reformer, 2001.04451. Lample et al., 1907.05242. Olsson et al., 2209.11895. Martins and Astudillo, 1602.02068. Sun et al., RetNet, 2307.08621. Poli et al., Hyena, 2302.10866. Katharopoulos et al., 2006.16236. Yang et al., GLA, 2312.06635. Su et al., RoFormer, 2104.09864. Gu and Dao, Mamba, 2312.00752. Ma et al., BitNet b1.58, 2402.17764. Liu et al., Infini-gram, 2401.17377. Recchia et al., Encoding Sequential Information in Semantic Space Models, 2015 (cites Sahlgren, Holst and Kanerva 2008).

From memory, not fetched: Krotov and Hopfield, Dense Associative Memory for Pattern Recognition, 1606.01164. Plate, Holographic Reduced Representations, 1995. Kanerva, Sparse Distributed Memory, 1988. Behrouz et al., Titans, 2501.00663.

In-repo: `docs/program/TRUNK-SPEC.md` (E3, E4), `docs/loop/tasks/m2-train-grounded-replies/claude-524/REPORT.md` (PR #4612), `docs/research/reviews/pi-review-2026-11-16/C-external.md`, CHARTER 3.3, 3.10, 4.2.
