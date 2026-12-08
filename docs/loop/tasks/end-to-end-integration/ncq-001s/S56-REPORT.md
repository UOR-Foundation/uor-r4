# NCQ-001S.56 | Native next-token credit can improve second-source support, not heldout second-fact answers

**Disposition: COMPLETE original frozen-model Mac-native experiment. All preflight tests and independent audit PASS. Actual second-fact heldout greedy success, strict reciprocal binding and full semantic qualification FAIL. No model/optimizer/serving promotion.**

## Immutable native provenance and scientific guardrails

S56 preregistration committed first at 719f158b3, Rust original native research harness pinned before execution at 3a4b4f90a. Isolated worktree ncq/001s56-query-source-election-20261203 from full S55 research head 8eb180528; upstream protected GitHub S46–S55 chain remains open. Exactly one original native Mac release program completed, **exit0, 600.63 seconds**; exactly **1,065 immutable original JSONL receipt records** SHA256 38e7a35ebea1d5dc800683d0b9efa2d03c218d9f99245ad4c051c2b79cf15254; independent read-only audit summary SHA256 37b510763cf45044fa10d0fec61cea1c514fbc771631c02dd4792b293aab5196, PASS. Native core library 139/139 tests and original harness 2/2 tests PASS before original run. Raw receipt stages: input_seal1, gradient_seal1, trained_model6, readout528, coarse_margin528, integrity_gate1.

Original frozen UORBFY04 model SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 verified natively and independently. **Reserved S21 TEST sealed.** All original production native KV writer/reader, WQ/WK butterfly, sparsemax, coarse/fine hierarchy, optimizer and full backward remain unchanged. No source/gold memory-address training, actor rules, output-time target injection, transformer, softmax, trained checkpoint serialization or promotion. Original S25 historical TRAIN-fixture tokens are not new program-wide unseen identities, but strict actor pairs were excluded from S56's frozen original training gradients.

## Exact frozen identity and query training partition

Source TRAIN actors from articles 0,2,3, 24 original next-token BPE targets crossing actor side × source order × value swap, exactly **12 first-presented and 12 second-presented fact queries**; each source passage appears under both queried actor labels. STRICT gradient-heldout actors articles 1,4,5 (24 prompts/12 reciprocal episodes), extra identity6 (8), independent heldout rephrasing Which item did NAME carry? on articles1,4,5,6 (32), and unrelated ordinary original4 plus extended16 original BPE last-token sentences are evaluation only. Four separate S51 calibration ordinary sentences supply original next-token fine-readout training gradients only; never overlap either ordinary heldout panel.

Native original S36 copy_only WQ/WK next-token gradient computed separately for each first-presented and second-presented source TRAIN group. Each 12-row gradient sum normalized by6 toward zero. Direct historical complete 24-row gradient normalized by12. Balanced native experimental gradient = half the sum of the separately normalized groups, integer toward-zero. This differs from historical 24-row /12 in **4,148 WQ/WK integer coordinates** due to truncation; those arms are not exact S55 repeats. Both gradient objectives agree on frozen original total source loss 49,505,138, with first group24,276,304 and second group25,228,834. Original 24-row default coarse/fine next-token gradients normalized by12; ordinary calibration fine gradient normalized by4 then quarter-added to fine. No source-address label in any gradient.

**Original WQ/WK gradient cancellation hypothesis is falsified for this fixed panel:** normalized first/second source-gradient dot product **positive 77,038,043,159,162,069,593**, first squared norm 81,841,769,658,735,978,670, second squared norm 76,178,142,548,998,334,827, giving **cosine +0.9756691**. All 12 paired actor-query gradients sharing the same source passage also have **positive** dot products, their cosines **+0.6981 to +0.8433** (mean ~+0.7735). The recorded combined-to-sum norm ratio ~0.49695 is affected by the **predeclared extra division by2**, so is NOT cancellation evidence. The original next-token credit directions mostly share a common component rather than strongly differentiating the actor query.

## Six original native full AdamW arms, 128 steps each

Original native full integer AdamW (lr_q8=512, wd_shift20, eps16, seed56, sparse_skip=true, learn_pkm_keys=true), byte-identical original model and fresh optimizer moments, frozen original native gradient directions:
- zero original all-zero native AdamW;
- source_reverse exact reversed historical 24-row /12 WQ/WK source gradient;
- balanced_source first12/6 plus second12/6 then divided by2, WQ/WK only;
- first_only first12/6 WQ/WK only;
- second_only second12/6 WQ/WK only;
- second_plus_readout_ordinary second12/6 WQ/WK + original full-source24 coarse+fine original next-token gradient /12 + quarter ordinary calibration fine-readout gradient.

No new training arms or post-result retune.

| Original native trained state at 128 steps | Source TRAIN24 total NTP | Strict identity-heldout24 total NTP | Rephrased heldout32 total NTP | Ordinary4 heldout NTP | Extended ordinary16 heldout NTP |
|---|---:|---:|---:|---:|---:|
| Zero | 49,542,390 | 50,641,727 | 66,983,722 | 5,226,202 | 25,240,473 |
| Reversal | 50,356,739 | 50,499,961 | 66,784,700 | 5,222,400 | 25,245,432 |
| Balanced source | 29,712,661 | 34,501,176 | 45,771,439 | 5,227,948 | 25,239,607 |
| First-only | 30,362,997 | 34,753,203 | 46,043,967 | 5,227,052 | 25,237,979 |
| Second-only | **28,923,275** | 35,135,942 | 47,050,819 | 5,227,358 | 25,239,161 |
| **Second+readout+ordinary** | **15,274,536** | **33,310,570** | **43,440,235** | **5,215,021** | **25,048,535** |

The second+readout branch improves original strict-heldout total NTP by **1,190,606** and rephrased heldout NTP **2,331,204** relative balanced source while preserving BOTH ordinary heldout panels versus matched zero by **11,181** (original4) and **191,938** (extended16). These are true original native full coarse+fine correct-token losses, **not generated-answer correctness**. Second-only improves extended16 ordinary slightly but regresses original4 by +1,156 and fails language nondegradation.

## First/second query-conditioned source votes and actual real greedy outputs

Strict gradient-heldout identity24, original question surface, all genuine native output:

| Original 12 first / 12 second query metric | Zero | Balanced source | First-only | Second-only | **Second+readout+ordinary** |
|---|---:|---:|---:|---:|---:|
| First-presented gold-source strictly positive sparsemax | 0/12 | 12/12 | 12/12 | 12/12 | **12/12** |
| **Second-presented gold-source strictly positive sparsemax** | 0/12 | **1/12** | 0/12 | **4/12** | **4/12** |
| Actual second gold-target source copy-slot positive vote | 0/12 | 1/12 | 0/12 | **4/12** | **4/12** |
| Actual correct first-fact greedy BPE | 0/12 | 3/12 | 2/12 | 2/12 | **6/12** |
| **Actual correct second-fact greedy BPE** | 0/12 | **0/12** | 0/12 | **0/12** | **0/12** |
| Full original two-sided correct reciprocal episodes /12 | 0 | 0 | 0 | 0 | **0** |

Thus the original second-only native WQ/WK gradient shifts strict heldout positive correct-second-source sparsemax **1/12 to 4/12** without gold-source label or oracle; correct first-source support **12/12** is retained. But **the strict second-source greedy output gate fails** even with native trained coarse/fine readout. On the source TRAIN24 panel the second+readout arm generates **2/12** actual correct second-fact BPE tokens, but **zero** on STRICT heldout, EXTRA identity6 or rephrased heldout; therefore no qualifying generalized query-conditioned inference.

| Original real second+readout outcomes | First-presented actual correct greedy | Second-presented actual correct greedy | First/second positive gold source |
|---|---:|---:|---:|
| Source TRAIN24 | 8/12 | 2/12 | 12/12 and 6/12 |
| Strict heldout identity24 | **6/12** | **0/12** | 12/12 and **4/12** |
| Extra identity6 eight | 0/4 | 0/4 | 4/4 and 1/4 |
| Rephrased heldout32 | 4/16 | 0/16 | 16/16 and 4/16 |

Native strict-heldout second+readout 24-prompt classification: **8 no strictly positive gold-source transport**, **8 positive gold source but pure-copy target coarse not top1**, **2 pure-copy target coarse winner defeated by raw/mixed coarse competition**, **6 genuine correct next BPE**, all first-presented. No fine-only errors on strict panel. This is direct evidence that increased second-source sparsemax support still frequently loses the native copy competition or final original mixed coarse output.

All 528 original native readout observations and all 528 original 64-cell score diagnostics passed independent original step/fast prepared greedy parity, genuine causal KV source-key lag, 64 original mixed coarse scores, selected 64 fine scores, native original true total/coarse/fine next-token probe parity and original integer Q15 mixed-head reconstruction.

## Preregistered gate dispositions and next track

**Integrity PASS**; original frozen inputs and tests, 6 original native model arms×128 steps, 528 actual original native readouts, independent 1,065-receipt audit, reserved S21 sealed.

**Gradient cancellation hypothesis REJECTED:** high positive aggregate and paired source gradients, no negative-dot query pairs.

**Original second-fact source-support improvement PASS:** strict heldout 4/12 second source positive / true target copy weight versus balanced 1/12, first fact 12/12 retained.

**Original STRICT heldout second-fact correct greedy gate FAIL:** 0/12 for second_only and second+readout, required at least one.

**Original and lexically rephrased two-sided reciprocal episode gates FAIL:** all 0/12, need at least three across at least two heldout identities.

**Original heldout native loss and ordinary preservation PASS** for second+readout+ordinary: training better zero/reversal, strict and rephrased heldout total losses better balanced, and both ordinary4 and extended16 improve zero. Second-only independently fails ordinary4 and heldout NTP versus balanced.

**FULL SEMANTIC GEOMETRIC LEARNING QUALIFICATION FAIL; NO PROMOTED CHECKPOINT, OPTIMIZER OR SERVING RULE.** Actor fixtures were historical S25 research samples previously evaluated, not untouched program-wide new tokens.

**Scope note:** the pinned research harness inherited extra 0,½,2 whole-copy-factor counterfactual score records in addition to native actual 1×. They remain *read-only* auxiliary score diagnostics and are NOT training or original serving overrides; no model selection uses them. Independent auditor explicitly marks them and does not independently reconstruct native full BPTT.

**Recommended S57 (not performed):** audit original query-identity path through full multi-BPE actor query span, compare same-passage actor-swap influence on native original WQ/WK query-key and actual first-head source margins, and preregister a **common-gradient rejection / query-difference credit** original next-token-only control with native integer AdamW and reversal. Distinguish shared WQ/WK gradient component, inadequate actor-token integration and positional salience. Require heldout real second-fact answers, full reciprocal episodes, and original4 plus extended16 ordinary preservation. No gold memory-address gradient, actor rules, transformer/softmax, dynamic semantic target scorer, unsealed S21 or retrospective output-time changes.
