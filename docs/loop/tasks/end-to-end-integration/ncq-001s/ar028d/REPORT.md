# AR-028d: Shift-8 original next-BPE gradients reveal target-sensitive actor direction, not successful learning

**Scientific disposition: actual native optimized original-BPE BPTT and independent full integer Q64 adjoint audit PASS. Genuine target-dependent actor-relative downhill signal exists in SHIFT8 score competition, but no trained semantic source election or correct generated BPE has been demonstrated; NO checkpoint promotion.** Original frozen UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Original TRAIN article0/2/3 only, 24 input actor queries each with original correct and deliberately WRONG other-actor next-BPE supervision. Actual ring1/ring7 original native Rust runs were executed anew on Wick using precisely the AR028b research-only thread-scoped shift8 score competition, original top8/Q15 sparsemax and corresponding Q26 straight-through source score gradient. No strict article1/4/5 gradient examples or sealed S21 TEST.

## Definition of the measured signal

The native original final supervised step produces a 64D query-score adjoint g, before learned geometric relation transport or WQ backward. Source-entry integer centered sparsemax score credits dz_i produce g[d] = sum_selected round_shift26(dz_i * K_i[d]), with native activation clamp ±2^22. The physically requested actor source K_requested and the other actor source K_other are taken from a **separate original prepared forward only AFTER the native original next-BPE gradient was calculated**. Define D = K_requested - K_other; a positive S = −dot(g,D) indicates that a hypothetical local score-space gradient-descent update would increase the requested actor's source score relative to the other actor. The sign is NOT an exact finite-difference Jacobian of discrete topk, nor a performed optimizer update, generated answer, or reliable source election.

## New actual SHIFT8 original native result

| Original 24 TRAIN actor questions | Ring1 SHIFT8 | Ring7 SHIFT8 |
| --- | ---: | ---: |
| Correct-target original native query-score gradient nonzero | **24/24** | **24/24** |
| Original singleton positive sparsemax support | **0/24** | **0/24** |
| Requested actor key in positive support | 17/24 | 14/24 |
| Correct-target downhill Q64 actor-relative direction favorable | **17/24** | **15/24** |
| Correct-target downhill actor-relative direction unfavorable | 7/24 | 9/24 |
| WRONG-target downhill actor-relative direction favorable | 7/24 | 9/24 |
| WRONG-target downhill actor-relative direction unfavorable | 17/24 | 15/24 |
| Correct versus WRONG target changes complete Q64 score-gradient vector | **24/24** | **24/24** |
| Correct vs wrong target reverses actor-relative downhill SIGN | **10/24** | **6/24** |
| Both actor questions in a passage have favorable correct-target downhill directions | **5/12** | **3/12** |

**Additional controlled result:** in **all 24 matched ring1 prefixes and all 24 ring7 prefixes**, the correct-target signed downhill actor-relative score contrast is numerically GREATER than the deliberately wrong-target contrast. This is evidence of a local target-dependent language-loss supervision signal when source-score competition is sufficiently broad. This effect is not a semantic proof: some correct-target gradients still push the asked actor the wrong way, and sign reversal between correct and wrong occurs in only 10/24 and 6/24 cases. The same physical Q/K and selected source support are unchanged between target variants on each exact prefix.

By source article, ring1 correct-target downhill favorable counts: article0 **4/8**, article2 **6/8**, article3 **7/8**; wrong-target favorable counts 4/8, 2/8, 1/8 respectively. Ring7 correct-target favorable 4/8, 4/8, 7/8; wrong-target favorable 4/8, 4/8, 1/8. Thus the target-sensitive directional distinction is strongest on article3 and not consistent across all lexical pools. The sample is three TRAIN articles only and must not be treated as heldout accuracy or population generalization.

## Correct interpretation against previous AR028a/b/c

Original frozen SHIFT0 AR028a native final query-score gradients were nonzero in only 5/24 ring1, 0/24 ring7, and there were zero correct-vs-wrong actor-relative sign reversals. AR028d produces all 24 gradients under shift8, many favorable directions and meaningful correct-vs-wrong target sensitivity. So widening score competition **does uncover a real local language-supervision direction**, contrary to an overly broad claim that source credit is entirely indifferent to actual next-BPE labels.

HOWEVER, the separate actual native AR028b WQ/WK optimizer experiment under this SAME shift8 scored only 2/24 actor physical TOP1 winners ring1 and 0/24 ring7 after one update, and 0/24 actual correct greedy BPE in both, with worse original ordinary4 text loss. Wrong-target training achieved identical physical source-support/TOP1 counts. AR028d examines the frozen pretrain local gradient, not the parameter-space efficacy of an update; the intermediate learned geometric transport and WQ/WK projection, competition/copy, and actual decoding are still plausible blockers. A local desirable precondition is not a demonstrated learned retrieval mechanism.

## Reproducibility and proof boundary

Original research preregistered ORDER.md committed to GitHub BEFORE any new native experimentation. Based on canonical origin/main; the earlier unmerged AR028a/b research-only source tracing and score scaling were ported surgically, not assumed available in main. Only research-feature per-thread score scaling, exact AR028a observational Q64 score adjoint fields and a dedicated opt-in AR028d native 24x2 original BPE source trace are added. Original nonresearch shift0 semantics and model checkpoint serialization unchanged. Optimized native offline release build succeeded. Both actual frozen ring1 and ring7 research runs exited successfully with 52 JSONL records each: original model/tokenizer/partition seal, unchanged reference-prepared parity, 48 true/wrong masked original native BPTT rows, frozen completion, and thread score-shift reset.

The independent saved-only Python auditor reconstructs the exact original Q26 signed round_shift sum of native per-writer centered score gradients times the 64D physical keys, full ±2^22 clamp, actual original physically lagged writer steps and positive sparsemax support, same-prefix true/wrong Q64/K64/source identity, requested-minus-other physical key score projection, and all 24 factorial cases/12 reciprocal passages. The audit passes every original new native record and was rerun byte-identically. The auditor does **not** rerun full original native model BPTT/inference, nor validate exact derivatives of a discontinuous operator; actual native Rust performed original BPTT with the documented straight-through surrogate.

Original binary+Rust source+checkpoint+tokenizer SHA256 in evidence/native-binary-inputs.sha256. Both ring1/ring7 native raw JSONL/stderr SHA256 verified and mirrored byte-identically on Plexpool. Full independent audit JSON SHA256 mirrored on Plexpool, compact evidence/original-shift8-gradient-summary.json and evidence/full-native-96-query-gradient-cases.csv in this PR. No optimizer changes or model checkpoint promotion, no rented GPU or sealed S21 TEST access.

## Next falsifier

AR-028e should test **whether the observed favorable local original next-BPE actor-gradient directions survive a real SMALL native WQ/WK update under reduced step sizes and with quantitative per-prefix true-vs-wrong actor-key TOP1 margin**, not merely counts. A preregistered matched learning-rate ablation (including true/wrong BPE negative control, baseline original shift0, original shift8, and ordinary4) could isolate overshooting/discrete optimizer distortion versus loss-gradient/topology mismatch. Promotion still requires correct generated next BPE for later actor, actual reciprocal top1 source, complete generated reciprocal and ordinary-text nondegradation. Do not adjust source scores using the physical actor label as a training oracle.
