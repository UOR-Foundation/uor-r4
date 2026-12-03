# NCQ-001S.53 | Original native loss-derived coarse-readout gradient produces more genuine greedy answers, but reciprocal generalization and unrelated text remain unresolved

**Disposition: COMPLETE genuine one-shot native Mac original-checkpoint experiment. Independent read-only audit PASS. Native gate-credit reachability PASS; native coarse-readout credit reachability PASS. Native trained coarse+WQWK improves genuine original coarse-cell selection and greedy token accuracy from 4/32 to 9/32 and 8/32, respectively. Strict semantic/general language-learning qualification FAIL; no serving, model, or optimizer promoted.**

## Frozen protocol, original artifact and GitHub provenance

- Original S53 protocol `S53-ORDER.md` committed **before S53 executable work**, `791da2455`, isolated worktree `ncq/001s53-learned-coarse-gate-20261203` based on fully committed S52 research head `c87ab6da5`. Native standalone research harness and its tests committed **before any original checkpoint execution**, `8d8458da8`. Only one frozen original release Mac experiment executed: exit **0**, 220.82 seconds, **393 immutable original JSONL records**, SHA256 `0ff949942214c893bdc6871bb7e3464a0859173e637f32deff71a133c91d22c2`. Independent audit summary SHA256 `3dd670e485aee5bc0636cc5a63311ede31602298bcafea92309f11df7ed0a41d`; independent read-only auditor `s53/analyze.py` PASS. Preserve all receipts on protected dependent GitHub chain S46–S53.
- Original frozen UORBFY04 checkpoint SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; original tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`, verified by original harness and independent auditor. **Reserved S21 TEST unopened**. Original native production code, pure integer butterfly, sparsemax/top8, copy gates, coarse/fine readout, full native BPTT, AdamW and serving untouched; no newly trained checkpoint saved/promoted; no gold memory-index supervision, actor-specific grammar, manual source oracle, transformer/softmax runtime or fixed diagnostic vote multiplier deployed.
- Before original experiment, core native-vector library **139/139 tests** and standalone S53 harness **2/2 tests PASS**. All research output arose from the single original native execution, no after-result reruns or tuning.

## Registered six-arm real native AdamW training

All arms use the byte-identical frozen original model with fresh native optimizer moments and exactly **128 full original integer AdamW steps** at `lr_q8=512,wd_shift20,eps16,seed53,sparse_skip=true,learn_pkm_keys=true`. Gradients are computed **once** at frozen checkpoint from the exact original S25 article0 **eight** counterbalanced training prefixes (both queried sides × source-order reversals × value swaps), genuine correct-next-token BPE supervision only. The original `accumulate_sequence_grad` default backward and S36 research-only `copy_only` backward return **identical original native TRAIN loss** 17,641,517 on the frozen model. Isolate read-only gradients into the native supported original parameter slots, normalize eight-example aggregate by4 toward-zero, freeze each update direction throughout.

Original default next-token backward **genuinely produces nonzero gate and coarse-head gradients**, independently of S36 source-competition WQ/WK research credit:

| Original next-token-derived native gradient | Nonzero coordinates before /4 | Nonzero after /4 |
|---|---:|---:|
| Original default **copy gate weights/bias(es)** | 1,024 | **1,023** |
| Original default **coarse centroids + coarse head projection** | 75,902 | **71,945** |
| Research-only source-copy **WQ/WK** | — | **20,352** |

Six frozen-gradient AdamW arms: `zero`; `source_wqwk` (original S36 copy-derived WQ/WK only); `gate_only` (native default original gate gradient only); `gate_plus_wqwk` (disjoint original gate plus copy-derived WQ/WK); `coarse_only` (native original coarse-centroids and coarse-head-projection gradient only); `coarse_plus_wqwk` (disjoint original coarse + WQ/WK source gradients). All other original parameter gradients zero. **No correct memory-entry index was used to choose gradient slots or values.** Four original S44 ordinary sentences remain strictly heldout; four S51 ordinary calibration sentences are scored as secondary, *not trained*. The different actor article1 and fixed 16 additional S49 contexts are also evaluation only.

### Original actual next-token loss and true learned parameter changes (step128)

| Original full native model arm | Original 8 source TRAIN total NTP | TRAIN coarse loss | Article1 heldout NTP | Novel16 heldout NTP | Ordinary4 heldout NTP |
|---|---:|---:|---:|---:|---:|
| Matched `zero` | 17,650,251 | 8,820,979 | 16,071,605 | 33,299,788 | **5,232,446** |
| Source `WQWK` only | 8,832,736 | 4,391,788 | 12,425,642 | 22,032,928 | 5,233,632 |
| Original native **gate-only** | 17,576,520 | 8,791,203 | 16,129,302 | 33,281,222 | **5,256,022** |
| **Gate + WQWK** | 8,467,604 | 4,214,444 | 12,316,750 | 21,616,247 | **5,257,280** |
| Original native **coarse-only** | 14,545,228 | 5,715,956 | 15,718,324 | 32,368,563 | **5,231,464** |
| **Coarse + WQWK** | **6,876,370** | **2,435,422** | **12,124,589** | **21,448,949** | **5,232,657** |

- Native gate-only and gate+WQWK each changed **1,008/1,024 original copy-gate parameters** from frozen original (zero and WQWK-only changed **zero**), proving **true trainable gate reachability** with the original loss-derived gate gradient. Original native gate-only coarse TRAIN loss decreased **29,776** versus matched zero. Gate-only and gate+WQWK substantially damage ordinary heldout NTP (**+23,576** and **+24,834** vs zero).
- Native coarse-only and coarse+WQWK each changed **41,325 native coarse readout parameters** relative to frozen original; matched zero and source-only each changed **86** from optimizer decay/rounding. Thus the native original coarse-head gradient genuinely moves a different parameter configuration under native AdamW, with original coarse-only TRAIN coarse NTP decreasing **3,105,023** versus zero. Coarse-only *also improves unrelated ordinary heldout* by **982** versus zero but **does not** learn contextual source election or answer generation.
- The combined native coarse+WQWK arm reduces TRAIN coarse NTP another **1,956,366** versus source-only, while improving original article1 NTP **301,053** and novel16 NTP **583,979** versus WQWK-only. It also worsens unrelated ordinary heldout by a small but disqualifying **+211** versus zero, and therefore is not yet a general language learner.
- Gate+WQWK improves contextual NTP and adds one correct greedy answer over source-only, but ordinary-text degradation is far greater than with coarse+WQWK. These are distinct gate and head routes, not interchangeable numerical amplification. Original reference values are not directly comparable to other S-series optimizer seeds.

## Native original serving: source transported versus actual coarse/fine and greedy next token

At original step128, every arm was evaluated on the same **16 historically exposed S25** and **16 fixed S49 novel-context** prompts. A total **192 true native model/prompt readouts** plus **192 full 64-cell coarse-margin receipts** passed strict original copy-vote, actual causal KV source-lag, all 64 native mixed coarse scores, chosen-cell 64 fine scores, original native prepared-fast greedy parity, and original total/coarse/fine loss parity. The frozen S52 research-only vote factors `0, 1/2, 1, 2` are still produced *only* as exhaustive diagnostic counterfactual score traces; no factor affects original native serving or training.

| Real native 32-prompt result | Zero | Source WQWK | Gate-only | Gate + WQWK | Coarse-only | **Coarse + WQWK** |
|---|---:|---:|---:|---:|---:|---:|
| True historical gold source positive sparsemax | 1 | **19** | 1 | **19** | 1 | **19** |
| Actual gold-target copy-slot vote strictly positive | 1 | **19** | 1 | **19** | 1 | **19** |
| Correct target coarse output cell selected | 0 | **4** | 0 | 5 | 0 | **9** |
| Correct original native greedy next BPE | 0 | **4** | 0 | 5 | 0 | **8** |
| Complete **article1 reciprocal** correct greedy episodes | 0 | **0** | 0 | 0 | 0 | **0** |
| Correct greedy answers on 16 fixed novel prompts | 0 | **2** | 0 | 3 | 0 | **3** |

The **coarse+WQWK parameter updates create four additional actual correct next tokens and five additional actual correct target-coarse wins** relative to WQWK-only. It is an actual trained original native output improvement, not a source-index oracle or a 2× copy vote diagnostic. Specifically, its exposed article0 correct greedy count rises **2/8 → 5/8** while original new-context greedy rises **2/16 → 3/16**. Despite rank and source-positive support, **article1 remains without a complete reciprocal greedy correct-answer episode**.

Original coarse+WQWK exhaustive classification on 32 exposed/novel contexts: **13** cases lack positive gold-source transport, **7** have a positive transported source but wrong pure-copy target coarse winner, **3** have target pure-copy coarse winner defeated by mixed raw/coarse scoring, **1** chooses correct target coarse but wrong fine BPE, and **8** produce the correct next token. Contrast source WQWK alone: **13 no transport, 7 copy winner wrong, 8 mixed raw-copy losses, 0 fine-only failure, 4 correct answers**. Thus the *learned coarse head* specifically removes **five raw/copy mixed coarse defeats**, while revealing **one residual fine-readout failure**. Coarse head training does not repair source election in the remaining 13 inputs.

## Independent audit and strict gate qualification

Read-only independent audit `s53/analyze.py` (summary SHA256 `3dd670e485aee5bc0636cc5a63311ede31602298bcafea92309f11df7ed0a41d`) reverified exact frozen model/tokenizer hashes, predeclared six arms and gradients, 393 original receipt stages `input_seal1,gradient_seal1,trained_model6,readout192,coarse_margin192,integrity_gate1`, total/coarse/fine original NTP aggregation, every original 64-cell Q15 mixed-score parity, admissible coarse argmax, factor0 and factor1 parity, native original greedy, source positive and actual copy-target slot votes, all coarse failure-classification counts, and explicit heldout/reciprocal/parameter movement gates. The auditor does **not independently reconstruct the original butterfly backward**, nor byte-compare final native gate/coarse parameters to matched zero; gate movement is established via positive count vs original with zero-gate count0, and coarse movement via 41,325 vs the zero-control count86. No new trained checkpoint was serialized.

**Registered gate decisions:**
- Frozen original inputs, 139 native tests, 2 harness tests, one pinned native run, independent 393-receipt audit, unchanged serving, sealed S21: **PASS**.
- Original NTP-derived gate gradient is nonzero; 1,008 original gate parameters move and native coarse TRAIN loss improves: **LEARNABLE GATE REACHABILITY PASS**.
- Original NTP-derived coarse gradient is nonzero; 41,325 original coarse parameters move and native coarse TRAIN loss improves: **LEARNABLE COARSE CREDIT REACHABILITY PASS**.
- Gate+WQWK and coarse+WQWK increase original real correct coarse-cell selections and greedy next-token answers relative to WQWK-only: **LIMITED NATIVE OUTPUT SELECTION IMPROVEMENT PASS**.
- Gate+WQWK fails ordinary heldout badly (+24,834); coarse+WQWK fails ordinary heldout modestly (+211). Neither achieves 2 reciprocal correct article1 episodes or 4/16 correct novel greedy tokens: **FULL SEMANTIC LEARNING FAIL**.
- **Audit caveat on registration:** `S53-ORDER.md`'s full-learning wording mentions outperforming a reversed-gradient control, but the actual preregistered six-arm panel omits `source_reverse`. The reversal comparison is therefore **UNMEASURED and cannot qualify**. S53 is not rerun, and no later-source-seed reverse result is imported. Full semantic qualification fails regardless on independent heldout and reciprocal gates. The auditor explicitly marks this unmeasured clause.

## Recommended S54 (not conducted here)

The evidence now differentiates **learned native coarse-head correction** from gate-only parameter movement: native coarse gradient is highly effective at lowering genuine original coarse loss and improving actual greedy outputs *when combined with source WQ/WK credit*, while fine-head errors and source election remain. Next, preregister a **default original fine-readout gradient and balanced source+coarse+fine parameter-credit isolation** (native `g_readout_emb` and `g_head_proj_fine`) and a matched independent S44 ordinary calibration only as TRAIN, with *separate untouched* ordinary heldout, full reciprocal actor/value and novel lexical-surface evaluation. Maintain native original next-token-only supervision, true original sparse top8, pure-integer hierarchy, no actor-specific rules, no source gold address training, and original S21 TEST sealed. The required breakthrough is **actual reciprocal contextual next-token generation without unrelated-language degradation**, not a larger metric on already exposed training strings.
