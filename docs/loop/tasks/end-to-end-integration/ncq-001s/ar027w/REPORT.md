# AR-027w: original native copy-output score ablation

**Disposition: PASS native exact original 64-way loss parity and independent saved-only re-audit; copy mixing has no robust actor-discriminative advantage. Semantic source binding/generation still FAIL. No model promotion.**

## Original frozen experiment and meaning of counterfactual

The original UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 were verified. This is exclusively the 24 original TRAIN actor questions articles0/2/3, separate ring1/ring7, using the original AR027v genuine projected h_coarse and h_fine and true/wrong BPE token scores. All original AR027v source receipts were verified again and re-used unchanged. Original strict gradient articles1/4/5 and S21 TEST remained unopened.

The native Rust comparison calls the EXACT original butterfly_rotor::loss_and_grad_64 with the frozen native model.cfg.loss_kind **HuiBelkinRescaledSquare { pos_weight_k: 64 }**. Before considering an ablation, its recomputed original copy-mixed 64-way coarse+conditional fine losses MUST match all FOUR previously recorded original AR027v true/wrong coarse and fine losses for every case. This **passed 24/24 ring1 and 24/24 ring7**. The same frozen native Rust loss kernel is then called on the SAVED original raw projected head score vectors, before output copy mixing. There is no rerun of model forward, no new inference branch, changed projection, new checkpoint or gradient.

Here the no-output-copy comparison is **score-level only**: copy mixing is removed from the final original coarse/fine score arrays while the original projected hidden vectors and all upstream source-selection effects remain fixed. A complete native model with its copy head removed might have different hidden states, gradients or generated tokens. **Do not infer counterfactual no-copy greedy outputs from this test**, and do not claim copy mixing caused R4's failed relational binding.

## Actual original-versus-raw projected score comparison

| Actual original TRAIN metric (24 same-passage actor cases) | Ring1 | Ring7 |
| --- | ---: | ---: |
| True-target original next-BPE loss LOWER than wrong target (with actual copy) | **13/24** | **12/24** |
| True-target counterfactual score-only raw next-BPE loss LOWER than wrong target | **12/24** | **12/24** |
| Copy mixing IMPROVES wrong-minus-true loss advantage | 13/24 | 12/24 |
| Copy mixing WORSENS wrong-minus-true loss advantage | 11/24 | 12/24 |
| Copy mixing REDUCES actual true-target total loss | 15/24 | 13/24 |
| Copy mixing REDUCES true-target COARSE loss | **23/24** | **22/24** |
| Copy mixing REDUCES true-target conditional FINE loss | **6/24** | **4/24** |
| Copy voting explicitly includes the TRUE BPE slot | **2/24** | **0/24** |
| Copy voting explicitly includes WRONG BPE slot | 1/24 | 0/24 |
| Original actual greedy correct true next-BPE | **0/24** | **0/24** |

Positive advantage is defined precisely by **A = L_wrong - L_true**, so A>0 favors the correct original next-BPE. Copy's discriminative effect is A_original_mixed - A_raw_no_copy_score, positive if original copy mixing improves true-vs-wrong loss advantage. This is a comparison of full ORIGINAL coarse plus each candidate's own conditional fine loss, NOT flat fine-logit scores: each pair of original true and wrong BPE values is in DIFFERENT coarse cells.

| Aggregate original masked NTP loss over 24 TRAIN cases | Ring1 | Ring7 |
| --- | ---: | ---: |
| Original TRUE target with actual copy | 49,551,202 | 50,434,738 |
| Original WRONG target with actual copy | 50,332,931 | 50,492,243 |
| Frozen raw TRUE target, no output-score copy mix | 51,799,100 | 51,799,165 |
| Frozen raw WRONG target, no output-score copy mix | 51,936,074 | 51,936,668 |
| Actual original true-vs-wrong advantage | +781,729 | +57,505 |
| Counterfactual raw true-vs-wrong advantage | +136,974 | +137,503 |
| **Copy effect on advantage** | **+644,755** | **−79,998** |

The ring1 aggregate improvement is NOT a universal source-specific gain. By article block: article0 copy effect on advantage −51,089; article2 **+720,848**; article3 −25,004. Ring7: article0 −51,089; article2 −3,784; article3 −25,125. Across both geometries, copy does not robustly distinguish true from wrong token.

The finer decomposition explains much of the full-loss behavior. **Ring1** original copy-minus-raw true-token coarse loss sum −2,245,730 and true-token fine sum −2,168. Wrong-token coarse difference −1,907,565 and wrong-token fine difference **+304,422**. **Ring7** true-token coarse difference −1,790,484 but true-token fine difference **+426,057**; wrong coarse −1,822,784 and wrong fine +378,359. Thus copy tends to lower the true candidate's coarse loss while frequently raising its conditional fine loss; the competitor changes too. Most original copy votes do not even point to the correct actor's target slot (ring1 2/24, ring7 zero), so loss reduction alone must not be taken as evidence of a learned relational copy.

Original copy mixing changed the sign of the true-vs-wrong loss advantage for ONE case in ring1 (raw wrong-better to original true-better), and NONE in ring7. The native original greedy next-BPE was never the correct actor target, unchanged by this retrospective analysis.

## Proof and independent reproducibility

The preregistration ORDER.md was committed to GitHub before native execution. A new opt-in mode in the research-only AR027d harness loads the frozen original AR027v JSONL on Wick and calls native Rust **original** loss_and_grad_64 with frozen checkpoint model.cfg.loss_kind. Each optimized native run exited 0 with **26 JSONL rows**, comprising 24 full true-vs-wrong score ablation cases, source frozen input seal, and final unchanged/no-test seal. Its original mixed-loss checks are hard assertions against original native AR027v receipts, not approximate checks. The frozen original model bytes and tokenizer hashes were verified before execution, and the model bytes were unchanged at exit.

The independent Python auditor has a separate faithful exact integer implementation of the original HuiBelkinRescaledSquare 64-way loss with positive weight64. It reconstructs every original copy slot into all 64 coarse and the separate true/wrong fine vote arrays, exact original copy gate mixing Q15 rounding and i32 clipping, every original mixed loss and every raw score-only ablation loss, and the native Rust difference/margin identities. Original source case/target/slot and one-step causal writer lag identity verified. The audit passed **all 48 case pairs** and was rerun byte-identically. No full original forward/BPTT is reproduced by the saved auditor.

The original AR027v source JSONL/stderr and new AR027w 26-record JSONL/stderr have SHA256 verification and byte-identical long-term Plexpool mirrors, as does the independent native audit JSON. Compact full exact case-level evidence in evidence/full-native-copy-output-audit.json; original binary/source/input digests in evidence/native-binary-source-inputs.sha256, and independent audit result SHA256 in evidence/full-native-audit.sha256. Raw saved receipts /mnt/nvme2tb/r4-research/run-logs/ar027v-native-projected-head-ring{1,7}.jsonl and ar027w-copy-output-score-ablation-ring{1,7}.jsonl, identical mirrored copies under /mnt/plexpool/uor-r4-corpus/ncq-ar-scratch. No model checkpoint promoted, no source index training oracle, no S21 TEST, no rented GPU.

## Next falsifier

An economical next test is a **two-factor gate-vs-vote ablation** on the same actual original projected score arrays: (1) original raw scores (no score-level copy), (2) original copy gate acting on zero copy vote (gate-mediated attenuation ONLY), (3) complete original actual gate-plus-correct/incorrect copied votes. Recompute EXACT original native coarse/fine conditional loss to distinguish the contribution from **uniform score attenuation by the gate** versus **actual source-specific positive copy vote**. The ring7 model gives no positive votes for the correct source, yet true-target loss decreases in 13/24 cases; that makes this distinction specifically falsifiable. This is still only a retrospective score-level test, not a promoted geometric-language mechanism. A later actual training intervention must pass original strict reciprocal physical writer-source, second-presented generated BPE, full reciprocal generation, and ordinary4 nondegradation gates.
