# AR-018b METHODS | Original frozen language-order geometry

This expands the AR-018 actor-fact pilot using eight real Project Gutenberg prose works. It is **not** an experiment in trained language generation, and it does not establish a fractal dimension for language.

## Corpus and provenance

Eight US-public-domain English prose books, Gutenberg IDs **11, 84, 98, 345, 1342, 1661, 1952, 2701**, with original source URLs, source SHA256, excerpt-selection offsets and original token IDs in evidence/corpus-manifest.json. Original books were only temporarily downloaded onto the authorized Mac; the entire text files are not committed.

For every book, locate the first Gutenberg START marker, move to the next newline, select a valid UTF-8 codepoint at 20% through the body, take 12,000 UTF-8 bytes (adjusting end boundary), use the original frozen ByteBPE tokenizer, and take the first 256 encoded token IDs. All choices were registered before sampling.

Three independent frozen original-native sessions per book:

- **ordered:** the actual 256 ByteBPE tokens in natural prose order;
- **token_shuffled:** deterministic Fisher–Yates shuffle with unsigned xorshift64 seed 18018 + book ID;
- **block16_shuffled:** shuffle 16 intact blocks of 16 tokens with seed 18019 + book ID.

All three conditions preserve the exact original 256-token multiset, verified independently. One chosen excerpt per book, English only, no fixture actor-value source or sealed evaluation examples.

## Original native representation capture

Exactly **8 books × 3 conditions × 256 steps = 6,144 native original input-token steps**. The immutable UORBFY04 checkpoint is SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e; original tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377.

At every step, compare original ButterflyV4Model reference and ButterflyV4Prepared optimized results for greedy BPE, both hierarchical hidden vectors, all recurrent carry and exact entire KV memory. Record seven original native geometry representations:

| Representation | Ambient dimension |
|---|---:|
| Native token input embedding | 1024 |
| Final layer recurrent carry | 1024 |
| Coarse hidden state | 1024 |
| Fine hidden state | 1024 |
| Reader query | 64 |
| Writer projected candidate key | 64 |
| Lexical coarse-cell scores | 64 |

Additionally save the previously committed physical writer key. Validate that at input step t the actual committed key equals the previous step's candidate writer key, never the current key. Original reference/prepared and one-token writer-key-lag parity is checked at all 6,144 steps. No target next token is used or new checkpoint written.

The losslessly archived trace is split across eight individually compressed book files under evidence/trace-parts to avoid GitHub's 50 MiB file warning. The independent split_trace.py join command reconstructs the **exact original full gzip byte stream** SHA256 2f3eb3f271a2ebf0b8cc7d43efd5cafc11625a06d4141ed81535f243092335ec. The split and reassembled bytes were compared on the Mac.

## Offline metrology: distinct estimators

The following arithmetic is **offline Rust analysis**, not a UOR-R4 serving runtime operation. Each document, representation and condition is measured separately using exact deduplication of integer vectors.

**Minimum-spanning-tree energy:** Compute Euclidean MST total length on nested samples n=16,32,64,128,256 when enough unique states exist. Four deterministic random seeds 1818–1821. Least-squares slope beta fits log(MST energy) vs log(n). The tentative dimension 1/(1-beta) is reported only when all four slopes fall in (0,0.95). Invalid slopes are explicitly not interpreted as fractal dimensions. This is a finite-scale check, not an assumption that correlated causal states meet Steele-type i.i.d. regularity.

**TwoNN:** Independently measure the two positive closest-neighbor distances r1 and r2 for each exact-unique point. Estimate the dimension as inverse mean log(r2/r1), requiring sufficiently many nondegenerate ratios. This is a single whole-point-cloud estimate, *not* the four-seed MST bootstrap. Finite high-dimensional samples can bias it severely.

**Correlation sum:** Measure point-pair distances at quantile-selected radii 2%,4%,8%,16%,32%; fit log cumulative pair fraction vs log radius. The slope is separately reported and is **not automatically** an established fractal dimension. Quantile-selected scales and temporal correlation can bias it.

**Temporal locality:** For lags 1,2,4,8,16,32,64, compute average neighbor distance divided by a fixed-seed 512-pair random within-document baseline. A ratio less than 1 indicates local smoothness, not proof of semantic self-similarity.

**Coordinate shuffle:** Independently permute each writer-key coordinate column across the same 256 steps. This preserves 64 component marginals but destroys their joint covariance. It is distinct from token-order shuffling.

## Known controls and independent audit

Synthetic controls: 512-point Sierpiński triangle via affine contraction iteration (30 burn-in), uniform square, uniform cube, independent 64D uniform cloud. All pass through exactly the same integer-scaled metrology and sample-size logic.

Independent standard-library Python verification checks all eight full Gutenberg source and 12,000-byte excerpt SHA values, every original and shuffled BPE token ID, all 6,144 reference-stream writer-key lags, all 43,008 vector lengths and fixed embeddings per token ID, and the exact same embedding point set for every token-order condition. It independently recomputes a native n=16 Euclidean MST using **Kruskal**, rather than the Rust Prim implementation, and independently recalculates TwoNN for original and token-shuffled book-11 writer keys. Both crosschecks pass. This is separate arithmetic code but **not authenticated external peer review**.

## Research limitations

The source paper arXiv:2311.10217 proposes language fractal sets for n-gram embeddings; this analysis measures frozen recurrent-model representations instead. They are different mathematical populations. We use only one frozen model, eight mid-book English snippets, 256 tokens per condition, and no learned parameters. Token shuffling changes subword fragments, phonotactics, local syntax and causal state; an effect can reflect any of those rather than long-range semantics. Sixteen-token block shuffling preserves local dependencies and should not be treated as proof that a sixteen-token fractal scale exists.

High-dimensional geometry, duplicate embeddings and correlation across sequential states violate assumptions of several asymptotic dimension estimators; all must be treated as **finite-sample order-sensitive diagnostics**, not universal linguistic constants. No new prose/reasoning/reciprocal-source success, model training, production integration, GPU/WASM parity or sealed S21 TEST access.
