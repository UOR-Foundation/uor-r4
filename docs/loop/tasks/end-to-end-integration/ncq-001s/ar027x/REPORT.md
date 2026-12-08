# AR-027x: Frozen original native copy gate attenuation vs source vote decomposition

**Scientific disposition: original native Rust exact loss-kernel execution PASS, independent saved-only source-score/vote/loss audit PASS, semantic actor binding still FAIL. No checkpoint promotion.** This continues the real frozen UORBFY04 original geometric research with unchanged model checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Original TRAIN actor questions article0/2/3 only, 24 each ring1/ring7. The original strict article1/4/5 gradient split and sealed S21 TEST remained unopened.

## Three frozen output SCORE conditions, not three models

**A RAW:** actual original projected 64-way coarse + each original true/wrong candidate's own conditional 64-way fine raw scores, with output copy mix absent. **B GATE ONLY:** native original Q15 gate values applied to those SAME raw projected scores, while every physical copy vote contribution is set to ZERO. **C ORIGINAL:** exact actual native projected 64-way copy-mixed output scores with original gates and selected physical copy vote weights. This is an offline OUTPUT SCORE ablation using unchanged projected hidden state. It is NOT a new native no-copy or zero-vote inference model and cannot establish counterfactual generated tokens or full-model gradient changes.

The actual model uses two 64-way conditional stages and the unchanged original native frozen HuiBelkinRescaledSquare { pos_weight_k:64 } loss. A_m = L_wrong,m - L_true,m, with positive advantage favoring the correct original next BPE. G=A_B-A_A isolates gate-mediated score attenuation; V=A_C-A_B isolates actual source-selected copy votes; G+V=A_C-A_A is the total score-level copy effect. Original native Rust butterfly_rotor::loss_and_grad_64 was called for ALL true and wrong coarse/fine stages in all three arms. Native research-only AR027d harness hard-asserts exact original AR027v mixed coarse/fine losses and prior AR027w raw counterfactual coarse/fine losses before accepting any gate/vote result. No BPTT, model update, source address supervision or inference operator change.

## Original native numerical outcomes (24 TRAIN cases per topology)

| True-vs-wrong next-BPE score-level metric | Ring1 | Ring7 |
| --- | ---: | ---: |
| RAW condition A, true target lower loss than wrong | 12/24 | 12/24 |
| GATE-ONLY B, true target lower loss than wrong | 12/24 | 12/24 |
| ORIGINAL FULL C, true target lower loss than wrong | 13/24 | 12/24 |
| Gate attenuation improves true-vs-wrong advantage | 12/24 | 12/24 |
| Gate attenuation worsens advantage | 12/24 | 12/24 |
| Source vote improves true-vs-wrong advantage | 6/24 | 4/24 |
| Source vote worsens true-vs-wrong advantage | 4/24 | 4/24 |
| Source vote has exactly zero advantage effect | 14/24 | 16/24 |
| Original full greedy correct actor BPE (observed C only) | **0/24** | **0/24** |

| SUM of wrong-minus-true NTP loss advantage (24 cases) | Ring1 | Ring7 |
| --- | ---: | ---: |
| A RAW projected output | +136,974 | +137,503 |
| B GATE-ONLY attenuation | +57,311 | +57,505 |
| C ORIGINAL gate plus source votes | +781,729 | +57,505 |
| **Gate effect G** | **−79,663** | **−79,998** |
| **Source-vote effect V** | **+724,418** | **0** |
| G+V total output copy effect | +644,755 | −79,998 |

Ring1's vote-specific improvement is sharply article-local, not a stable semantic rule. Source-vote contribution to the advantage: article0 +1; article2 **+724,416**; article3 +1. Gate attenuation contributions are negative in all three TRAIN article blocks: −51,090, −3,568, and −25,005. Ring7 source-vote effects: article0 +1, article2 −1, article3 exactly 0; the aggregate cancels to zero, with eight cases showing tiny nonzero changes due to native integer rounding. Ring7 never votes for the correct actor's BPE output slot in the original 24 questions; copy's substantial influence on loss is attributable to gate score attenuation and generic copied tokens, not correctly copied actor values. Its score-only copy mechanism does NOT exhibit a reliable true-vs-wrong discrimination benefit.

**Technical interpretation:** Native R4's copy head uses gate-mediated Q15 attenuation plus source-selected copy votes. A two-arm raw-vs-full copy comparison conflates these. This three-arm decomposition shows that gate-only score attenuation tends to reduce aggregate true-vs-wrong advantage by about 80k units per topology, whereas the ring1 vote-specific advantage is driven by one article and the ring7 vote-specific advantage is zero. The original next-BPE greedy output remains wrong for all actual original C cases. Neither removing copy nor widening sparsemax is justified as an isolated solution from this evidence. A score-level numerical benefit on one TRAIN article is not a learned actor/source relation.

## Independent arithmetic proof and reproducibility

Frozen ORDER.md committed to GitHub before actual AR027x execution. Optimized offline Rust AR027d research harness compiled and ran on Wick with frozen checkpoint/tokenizer hashes, unchanged original model.cfg.loss_kind, 26 JSONL records per topology (24 original TRAIN score cases, frozen model input seal and no-promotion completion). It executed the ACTUAL original native Rust 64-way loss kernel on the three score conditions. Original AR027v/AR027w results are exact hard assertions, not approximations.

Independent audit.py separately reconstructs EVERY original selected physical copy BPE slot and Q15 weight into the full 64 coarse and separately true/wrong conditional fine copy distributions, exact native Q15 copy mixing for original C, zero-vote Q15 gate attenuation for B, and actual raw arrays for A. It separately implements the original HuiBelkinRescaledSquare positive weight64 loss formula, exactly recomputes the 3×4 per-case original true/wrong coarse/fine component losses, all exact mixed/raw controls and every advantage/decomposition identity. **All 48 original case triples PASSED**, and audit replay was byte-identical. Full original AR027v, prior native AR027w and newly produced AR027x JSONL/stderr SHA256 checks passed, raw receipts mirrored byte-identically to Plexpool; full independent audit JSON also mirrored. Compact original source hashes and complete case-level evidence in evidence/verified-native-gate-vote-audit.json and evidence/native-binary-source-inputs.sha256. The independently saved-only auditor does not re-run model forward/BPTT or prove counterfactual generated BPE.

## Next research falsifier

The next cheapest useful test should look at WHY the original fixed protocol-prefix source dominates the original native 64D Q/K score, including score gap and per-coordinate geometric contributions for prefix vs both actor-value writers. Analyze actual Q64/K64 score selection in the original TRAIN and lexical-pair permutations, separating learned query orientation, writer key context, and rank-margin temperature before modifying the learning objective or geometric source election. No ungrounded source labels in training. Any new learned geometric mechanism must pass original strict reciprocal physical writer-source election, second-presented actual greedy BPE, full reciprocal generation and ordinary4 nondegradation, rather than only training loss or cosine.
