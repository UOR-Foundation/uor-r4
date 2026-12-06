# AR-028l: Original native reciprocal Q64 questions fail paired actor-key discrimination

**Disposition: actual original optimized native Rust Q64/K64 sources independently analyzed on Wick, two different saved-only mathematical audits PASS. No original reciprocal actor source preference, no generated BPE, no checkpoint promotion. RESEARCH RETAIN ONLY.**

## Frozen original research

AR028l ORDER.md was preregistered and pushed to GitHub BEFORE new numerical calculations. Inputs are original frozen UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377, native optimized AR028k physical source Q64/K64 traces for 24 original TRAIN actor prompts (12 same-passage reciprocal pairs) per topology ring1/ring7. Original strict articles1/4/5 and sealed S21 TEST never opened for gradient or experiment; no BPTT, optimizer or new model forward. Physical actor source addresses are strictly posthoc evidence selection, not a supervised runtime source teacher.

Each reciprocal factual passage has original question0 query Q0, question1 query Q1 and physically stored actor0 key K0, actor1 key K1, with K0/K1 verified byte-identical across both original question views. Let Dq=Q1-Q0 and Dk=K1-K0. The question-conditioned reciprocal contrast C=dot(Dq,Dk)=m0+m1 where m0=dot(Q0,K0-K1) and m1=dot(Q1,K1-K0), EXACT in signed integer arithmetic. A positive C says query-switch changes the relative two-actor key score in the intended aggregate direction but does NOT establish either actor wins its own original Q64 score comparison, let alone wins top1 against protocol and unrelated prefix sources. Both m0>0 and m1>0 is the minimal paired positive actor-key preference criterion. Scores are also independently checked against original native Q18 rounding.

## Actual saved original native TRAIN result

| Across 12 original reciprocal factual passages | Ring1 | Ring7 |
| --- | ---: | ---: |
| Dq Q64 differs across two actor questions | 12/12 | 12/12 |
| Dk K64 differs across stored two actor keys | 12/12 | 12/12 |
| Positive aggregate reciprocal contrast C | **7/12** | **9/12** |
| Negative C | 5/12 | 3/12 |
| BOTH Q0 and Q1 prefer their respective actor key by raw Q64 dot | **0/12** | **0/12** |
| Actor0 raw asked-minus-other Q64 score favorable | 6/12 | 8/12 |
| Actor1 raw asked-minus-other Q64 score favorable | 6/12 | 4/12 |
| Median normalized cosine(Dq,Dk) | **+0.0473724** | **+0.0813878** |
| Minimum cosine | −0.2137503 | −0.1717064 |
| Maximum cosine | +0.2172817 | +0.2525005 |
| Actual frozen original source TOP1 asked actor | 0/24 | 0/24 |
| Actual correct greedy BPE | 0/24 | 0/24 |

Per article original positive C: ring1 article0 3/4, article2 2/4, article3 2/4; ring7 article0 4/4, article2 3/4, article3 2/4. Ring1 article cosine medians +0.12159, −0.00112, +0.00303. Ring7 article medians +0.12789, +0.02094, +0.07715. Notably ring7 article3 actor0 has favorable own-key margin 4/4 but actor1 0/4; this indicates an actor-fixed preference rather than source-specific query discrimination. The original two physical actor keys can differ strongly, but the actual learned queries do not consistently select the right one.

## Deterministic original controls

The flipped actor-question mapping negates signed C exactly; it is a mathematical orientation control, NOT independent heldout data. Three preregistered deterministic cyclic shifts of the 12 key contrasts by +1, +3, +6 passages produce the following descriptive median cosines:

| Source key contrast paired with Q1-Q0 | Ring1 | Ring7 |
| --- | ---: | ---: |
| Correct original same-passage Dk | +0.04737 | +0.08139 |
| Mismatched cyclic +1 | +0.03610 | +0.12843 |
| Mismatched cyclic +3 | +0.02826 | +0.11306 |
| Mismatched cyclic +6 | +0.04970 | +0.05618 |

The same-passage contrast does not reliably separate from these predetermined cross-passage negative controls, especially ring7 where mismatched +1 and +3 medians EXCEED the correct contrast. With 12 original TRAIN pairs per topology, these are descriptive falsifiers only; do not attach a p-value, population-generalization claim or heldout-learning success.

**Interpretation:** Protocol-key dominance in prior AR028k is real, but is NOT the sole defect. The frozen original 64D question-conditioned geometric representation itself fails to produce even the necessary paired actor-vs-other key preference in ANY of the 12 original factual passages in either topology. Small positive reciprocal mean cosine is not semantic actor binding. This is negative evidence for the particular original UORBFY04 trained Q64/K64 configuration, NOT proof that learned geometric language modeling is impossible.

## Independent evidence and no-leakage boundary

Original AR028k fullscores native JSONL+stderr SHA256 checked, source immutable and mirrored byte-identically Plexpool. First saved-only audit.py verifies actual original model/tokenizer/train partition, all 119 original source rows and all 96 original four-mode Q/K observations, exact original actor keys consistent across original reciprocal Q64 questions, signed Q18 original source actor margins, Dq/Dk/m0/m1/C identity, all 12 factorial original passage pairs, original native source modes and original greedy BPE counts, and deterministic cross-passage controls. A SECOND independent_check.py reconstructs the same paired contrast from the real original native Q64/K64 evidence using NumPy int64 four-term dot expansion without consulting the first audit's mathematical helpers, and checks all 12 original passage contrast, m0 and m1 values EXACTLY on each ring.

Both independent audits PASS, rerun with BYTE-IDENTICAL resulting JSON, with original source and both audits mirrored Plexpool and SHA256 evidence. GitHub includes compact native summary, full original 24-passage case CSV, both audit programs and REPORT. Full saved original Q64/K64 vectors, 64-dimensional differences and all control results retained in original full audit JSON on Wick NVMe and Plexpool. Python did not rerun original neural forward or optimizer; original native Rust produced all source vectors and original generated BPE receipts. No model checkpoint, runtime scoring, or original source-address teacher introduced.

**Hard disposition: KILL / RETAIN RESEARCH ONLY.** No generated correct reciprocal actor BPE, original requested actor TOP1 or ordinary4 acceptance, sealed S21 TEST still unopened.

## Next falsifier

Use authentic saved native original AR028d full 64D correct/wrong next-BPE query-score gradients to ask whether language supervision's per-question Q64 gradient aligns with question-difference Dq and physical key difference Dk. This distinguishes a missing semantic query representation from a potentially useful gradient that the WQ/WK parameter projection, quantization and batch common-mode have failed to retain. Pre-register sign and per-article controls, no source index as a training teacher, no new expensive full model run, and no model promotion without original reciprocal generated BPE and ordinary4 nondegradation.
