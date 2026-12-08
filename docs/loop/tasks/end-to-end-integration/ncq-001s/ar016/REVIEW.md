# AR-016 internal adversarial review | Full source support is not a learned relation

**Review status:** Authoring-session architectural critique supported by a separately implemented Rust saved-receipt arithmetic auditor. This is **not** a fresh-context independent exact-head PR reviewer or an approval to train, merge or release a model.

| Gate | Finding and source-level limitation |
|---|---|
| Frozen checkpoint, tokenizer and split | **PASS**: original exact UORBFY04/ByteBPE SHA; 24 historical TRAIN plus 24 historically exposed gradient-unseen actor questions, extra6 and sealed S21 TEST unopened. No original model mutation or trained checkpoint |
| Original native causal source and writer lag | **PASS**: per-prefix original reference equals optimized prepared execution for greedy, both hidden heads, recurrent carry and all KV memory. Physical pending writer-key provenance crosschecked against original stored value tokens |
| Independent original frozen baseline | **PASS**: saved-only Rust auditor compares all 24 TRAIN Q64/K64/source-score/writer-step/BPE outputs with original AR-009 pinned receipts. It independently recomputes 1,524 integer scores and original top-eight/sparsemax positive support |
| Full source Q15 support | **PASS in tested domain, not universally**: fixed source-address-free floor 65,536, deterministic Q15 normalization and fractional remainder, 1,524/1,524 positive weights, 32,768 total mass per prompt. Over 64 entries, arithmetic overflow or Q15 rounding to zero under extreme scores causes refusal |
| Previously unsupported source sensitivity | **PASS, input-score perturbation only**: original sparse zeros 1,444; all 1,444 have nonzero weight-vector response under +1,024 and -1,024 single-source score shifts. This is not end-to-end next-BPE learning credit |
| Actual stored actor-value coverage | **PASS for representational support**: original positive actor source 4/48; full-source coverage positive 48/48, mapped from original physical token values to lexical slots. No gold expected token or actor-source address enters the normalizer |
| Actor-conditioned semantic ranking | **FAIL**: original source preference remains 23/48 under the monotone full-support map; zero reciprocal actor pairs; physical first-source bias persists |
| Generated language and ordinary preservation | **NOT RUN for altered model**: frozen original correct next BPE 0/48; no changed coarse/fine native output, actual next-token-loss credit, trained model, ordinary4/16 transfer or blind qualification |
| Known-frame quaternion law | **PASS within Q8**: 12,192 exact shared Q8 score/coverage checks, 1,524 known independent i/j reader-writer relative restores; no clipping. Does not infer contextual frames or prove actual source-order invariance |
| Value-mass conservation | **PASS**: all 48 physical-source lexical coarse/fine mass partitions and 3,072 exact cell checks. Saved token-to-slot consistency/injectivity independently checked across observed values |
| Runtime and parity | **PARTIAL**: extra O(N log N) remainder allocation after the original O(64N) score scan, bounded N<=64, one-head frozen sample, no multihead, advancing cursor, WASM/GPU or throughput proof |
| Independent exact-head research review | **OPEN**: separately coded Rust arithmetic auditor was still authored in this session, not an authenticated independent source reviewer |

## Critical counterarguments

The normalized source weight is monotone in the original native score within a query, so source ordering is unchanged. Assigning every entry positive Q15 mass cannot create actor-conditioned discrimination, and spreading mass across irrelevant BPE tokens may dilute the true source value. The observed correct actor source weights of 761–1,531 represent a small fraction of 32,768. Whether that representation overcomes the raw coarse-language prior is **not tested**.

The bounded +/-1024 score intervention is made after the learned original Q/K projections. It verifies sensitivity of this proposed integer normalizer, not an implementable native parameter update through genuine next-token loss. Without a demonstrated backward or finite-candidate credit path through source weights and lexical output, training could remain blocked.

Using the actual memory value token and the native vocabulary permutation is lawful. Using the future expected BPE token or the gold actor source address to select or create source weights would violate the research rules. The harness and auditor use identities and target BPE solely after all-source weights are computed, for grading.

Q8 mathematical invariance under known frames cannot be equated to semantic equivariance under natural source-order reversal. AR-009 found that original learned WQ/WK do not commute with an exact Q8 input-frame transform. No source-aware or actor-specific latent relation was learned in AR-016.

## Independent reviewer request and decision

Inspect the exact source order and original checkpoints, native B=65536 normalization, i64 arithmetic and Q15 rounding, remainder tie behavior, bounded length refusal, pending-key source provenance, original physical values and vocabulary mapping, and the distinction between source score responsiveness and actual original next-BPE loss gradients. Independently reproduce the pinned AR-009 Q64/key/source/greedy comparison and the full-support results.

**Verdict:** AR-016 passes as a bounded source-support and local score-sensitivity diagnostic. It fails semantic actor-source ranking and does not qualify generated language, actual next-token learning credit or production serving. The next proposed AR-017 experiment must demonstrate a real original-native loss path through the same source/lexical representation, without gold source addresses, before attempting a trained model.
