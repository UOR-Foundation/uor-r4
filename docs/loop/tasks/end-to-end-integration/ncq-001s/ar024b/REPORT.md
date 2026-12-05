# AR-024b: Exact native gradient starvation localized to single-support sparsemax

**Disposition:** Completed original native on-Wick gradient instrumentation, exit0; independent saved-only cross-receipt audit PASS. No original checkpoint, production serving or optimizer changes. S21 TEST sealed. No model promoted.

## Evidence and execution fidelity

- Preregistration committed BEFORE instrumentation and experiment as a20c9864f.
- Original backward feature-only instrumentation and Rust research harness committed BEFORE original run as dc3b2e6c9. Follow-up read-only support trace clarification pinned before FINAL original run as 779e5bef0.
- Original frozen UORBFY04 model SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and ByteBPE tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 independently verified. Original AR-024 input native receipt SHA256 0070076fde3b0b9fdd3fe0cd03352ae91639bfa535fe4cd1c41d397046d47cd4.
- Exactly 24 original source cases, historical S49 articles 0/2/3 x both fact orders x both value swaps x both actor queries. All use original final masked true BPE next-token learning objective, no source-address oracle. Both uninstrumented and instrumented ORIGINAL ButterflyV4 backward computed EXACT SAME original full hierarchical next-token loss and 22,528-coordinate signed WQ/WK parameter gradient on every one of 24 examples; all per-example gradient SHAs matched historical AR-024 original receipts.
- Original reference and fast native forward match at every real input token, including greedy, coarse/fine hidden, carry, full causal KV and one-token source-key lag. Frozen model rehashed unchanged at end. No model training steps, AdamW, serving patch or prohibited architecture.
- Core native Rust tests 152/152 PASS. Final immutable 26-row native receipt SHA256 21ee5d0e059214e3ac5e9724d0acc7d7efce43e26a227a1d06569cce2c9d8e9e: seal1, cases24, summary1; contains 804 individual native backward step records.
- Independent saved-only Python audit SHA256 0de85ef4db0255ed44ec703afa6d1646398f673aee157e7bd3a89233797c5ba0. It verifies model/tokenizer/previous AR024 receipt hashes, all 24 exact original loss and source-gradient SHAs, forward parity assertions, physical source support stages and all cases. It does not separately reimplement complete native Butterfly BPTT, serving forward or optimizer.

## Localized original causal credit boundary

All 24 original final supervised token computations had eight physical first-head KV picks, an active original copy vote gradient with eight nonzero copy dp entries and a nonzero copy dg, an active copy gate (~20,100 Q15), no advancing cursor and nonzero residual-read dr (~1,009 to 1,019 coordinates). Original Wv, copy-gate and output gain parameter gradients were nonzero on ALL 24 examples. This excludes mere absence of causal memory, a closed copy gate, or missing all loss credit as explanations for WQ/WK gradient starvation.

| Final supervised original first-head measurement | 12 examples with zero WQ/WK gradient | 12 examples with nonzero WQ/WK gradient |
| --- | ---: | ---: |
| Physical head0 candidates picked | 8 | 8 |
| Original sparsemax strictly positive support | **1** | **2 (nine cases) or 3 (three cases)** |
| Original copy dp nonzero positions | 8 | 8 |
| Original read dr | nonzero | nonzero |
| Nonzero rounded read dp | **1** | 2 or 3 |
| Nonzero mean-centered native score dz | **0** | 2 or 3 |
| Pre- and post- Q/K integer score-product rounded components | **0** | 128 or 192 (one query dimension was rounded out once) |
| Original query dq_full | **0 of 64** | **64 of 64** |
| Original native WQ parameter gradient | **zero** | nonzero |
| Original native WK parameter gradient | **zero** | nonzero |
| Copy gate, Wv and output-gain parameter gradients | **nonzero** | **nonzero** |

**Mechanistic conclusion:** Under original active-set sparsemax score learning, support of one has no independent score direction: subtracting its mean from the sole supported dp produces zero centered score derivative dz. In the 12 observed original single-support cases this wipes the final query score adjoint, and all earlier source/key parameter gradients remain zero. When support is two or three, distinct local credits leave nonzero centered score adjoints and gradient reaches WQ/WK and earlier writer-key states.

This is a localized original-BPTT diagnosis, not proof that single-support behavior destroys all gradients in every geometric model. Other original native parameters receive gradients in these same cases, and the complete model could in principle exit this regime through other updates. No softmax is required or recommended. The original copy gate is not itself closed.

## Qualification and explicitly unfinished control

**Main preregistered gradient parity and support-boundary diagnosis PASS.** Original native trace cross-check PASS. The original protocol also requested observational alternative ReadOnly/CopyOnly/Combined prediction-competition credit controls. Those separate surrogate experiments were NOT executed, and their behavior is explicitly UNMEASURED rather than implied. There was no new trained model and no heldout-answer evaluation here, so this cannot count as geometric language learning.

The next falsifier should compare bounded research-only target-BPE-derived off-support native query/key gradient paths from existing S36 prediction-competition machinery against the exact original gradient while leaving original sparsemax/top8 forward unchanged, with strict actor-query and ordinary-prose controls. Its extra off-support score derivative is an approximation rather than the true Jacobian of sparsemax, and must never be promoted without genuine reciprocal source selection and generated BPE success. Continue sealed roadmap AR-025 spherical packing/charts and AR-026 integer JEPA only after preserving this source-credit boundary in training controls.
