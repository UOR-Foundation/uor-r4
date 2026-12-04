# AR-019a METHODS | Causal scale-resolved native falsification

**Preregistered in ORDER.md before the experiment.** This is original UORBFY04 native CPU research, not a new fractal language architecture, model training or production serving modification.

## Source and matched controls

Four original public-domain Gutenberg source books: **11, 84, 98, 345**. Reuse the exact original frozen ByteBPE first-256-token sequences from AR-018b committed corpus-manifest SHA256 a2415cbc458f487f3aa7be4a3875cbc26bdb8efb3d84b679f2615946bb5bc43d. The AR019a original token order, full token shuffle and block16 shuffle are byte-identical BPE sequences to the old native experiment.

Run ten conditions per book: ordered, fully token shuffled, intact token blocks of sizes **2, 4, 8, 16, 32, 64** shuffled, punctuation-terminated sentence groups shuffled and blank-line paragraph groups shuffled. Every variant preserves exactly the same 256 ByteBPE IDs and their counts. Original full-token and block16 shuffles are reused verbatim from the prior experiment; other seeds and group boundaries are in the committed manifest and pure Rust generator.

Sentence boundaries are a mechanical byte-level heuristic over the original tokenizer-decoded tokens: punctuation followed by whitespace, rounded to the next complete BPE token. The four excerpts have **7, 6, 10, 4** identified sentence groups. All four excerpts have **only one identified paragraph**; therefore their paragraph-shuffle conditions are **identity shams, explicitly not evaluable**. This is not a true grammatical parser and cannot establish paragraph-level semantics.

The untrained negative control is a freshly seeded UORBFY04 with the original model's architecture config, vocabulary permutation, KV/copy components and lookback presence, but newly initialized parameter values. It is never trained or saved as a production checkpoint. Run it on books **11 and 84** under original, full-token-shuffled and block16-shuffled sequences. Total population: **4 × 10 + 2 × 3 = 46 independent streams**, each 256 input steps, **11,776 native original-model steps**.

## Actual native measurement

At every input token, the original native reference and optimized prepared path are compared for identical target-free generated BPE, 1024D coarse/fine hidden vectors, recurrent carry and all physical KV memory. Original one-token writer-key lag is checked: a step's candidate projected writer key becomes the physical committed key only at the following input step.

Record original reader Q64, writer candidate K64, 1024D coarse/fine hidden vectors, current BPE, next input BPE for offline grading and genuine target-free greedy output. At fixed positions **15,31,47,63,79,95,111,127,143,159,175,191,207,223,239,254**, separately call the existing original-native hierarchical next-token loss probe on a clone of the causal native session using the actual next BPE as the loss target. This gives **16 genuine original native next-token loss samples per stream, 736 total**. The future target does not enter source selection or greedy prediction. Shuffling changes the future next-token distribution, so these are controlled model-behavior comparisons, not semantic-correctness proofs.

## Offline scale metrology

For each independent book/model/condition sample, deduplicate exact vectors and estimate four-seed MST α=1 log-energy slopes on n=16/32/64/128/256, the separate TwoNN nearest-neighbor dimension proxy, correlation-sum slope on small distance quantiles and token-lag distance ratios. Independently shuffle each writer-key coordinate across time, preserving coordinate marginals as a geometry-only negative control. Include calibrated Sierpiński triangle, uniform square/cube and uniform 64D synthetic controls. Offline f64 distance arithmetic is not introduced into the original native runtime.

Present document-paired, separately reported intrinsic-dimension estimates and native prediction outcomes as block sizes increase. Fail the hypothesis of clear scale-resolved hierarchy if signals are inconsistent or equally strong in an untrained control. Do not infer fractal Hausdorff dimension, grammar, or long-distance semantic understanding from a finite-sample scaling slope.

## Independent preservation

Saved-only independent Python verification checks original manifest SHA, every token multiset and deterministic group permutation, all 11,776 input IDs and writer lags, all 46 stream loss/probe counts, 2,048 exact pre-existing AR018b ordered/block16 native geometry and output receipts, 32 previous exact metrology entries, and independently recomputes selected TwoNN estimates. Audit does not load original trained weights or reproduce full BPTT. Its author-session implementation is not authenticated separate peer review.

No original checkpoint, tokenizer, protected main, S59 or other worktrees may be mutated. Sealed S21 TEST remains untouched. All previous failure results, especially AR017's actor-source and ordinary-language deficits, remain the model qualification baseline.
