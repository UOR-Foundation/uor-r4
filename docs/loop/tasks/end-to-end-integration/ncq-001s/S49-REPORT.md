# NCQ-001S.49 | Balanced native copy-credit improves reciprocal source ranking, but fails reciprocal answer generation and ordinary-text preservation

**Disposition: COMPLETED preregistered, single frozen-checkpoint native Mac run; independent audit PASS; strict semantic/general-learning qualification FAIL.** The research reveals a bounded advance in the correct direction: counterbalancing original next-token copy-derived credit across both fact orders, value swaps and queried sides improves true gold-source rank1 and novel-context prediction relative to the positional two-example baseline. However, the native model **does not answer both roles correctly within a reciprocal article1 episode**, fails the preregistered novel 4/16 greedy threshold and worsens ordinary unrelated-text loss versus zero. No trained checkpoint, actor rule, semantic selector, or optimizer promotion.

## Protocol and original experimental integrity

- Protocol S49-ORDER.md committed **before S49 executable** as `3d8f320e0`, native Rust research-only harness pinned **before first original frozen model execution** as `999cc1b39`, isolated clean Git worktree `ncq/001s49-position-invariance-20261203` based on complete S48 research head `2f703b23f`. Parents S46→S47→S48 remain subject to protected GitHub branch merge requirements; no direct merge into parent research branch.
- Original frozen UORBFY04 checkpoint SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` and tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` verified by original release harness and independent read-only auditor. **Sealed S21 TEST never opened.** No production native forward/rotor, original next-token loss, causal KV writer, native top8/sparsemax, original AdamW or tokenizer code altered; no model checkpoint saved.
- **139/139 original native library tests and 2/2 research harness tests PASS** before original single native execution, completed exit0, 146.55 seconds. **215 immutable JSONL records** in `s49/evidence/native-once.jsonl`, SHA256 `ce3f201c36c9ba52e90af780c73ef04e0dafaf16e3e8cb1b6a51b7cac3e2a654`. Independently audited complete grid and gates by `s49/analyze.py`; summary SHA256 `9f84138ff613541f3553b925e8acd379a554706f6272b26913f298000b6922fa`. No post-result rerun or tuning.

## Fixed native next-token-only training comparison

Original S25 article0 two queried-side normal-order examples used as *unbalanced copy-credit* baseline. Fixed *balanced copy-credit* training panel includes eight original S25 article0 examples crossing **fact-order reversal × value assignment swap × queried side**, each with its genuine ordinary original next-token BPE target. The pre-existing general S36 `copy_only` surrogate gradient is calculated once at the same frozen checkpoint, WQ/WK shared integer butterfly slots only; the balanced raw sum is **divided by exactly 4 toward zero** to compare the 8-row aggregate to the 2-row raw sum. All other gradient slots zero. Four independent native arms: zero AdamW, frozen two-prompt copy-credit, frozen normalized eight-prompt copy-credit, exact reversed eight-prompt credit. All use the same original model initial weights, new native moments and **128 full native AdamW steps**, `lr_q8=512,wd_shift20,eps16,seed49,sparse_skip=true,learn_pkm_keys=true`. Fixed step checkpoints 0,8,32,128; no gradient re-estimation, scale adaptation or checkpoint selection.

**Held-out panels:** S25 article1 eight exposed source/value query variants (different pair) and four pre-existing original ordinary-text final-next-token sentences. Additional **16 independently generated evaluation contexts** from S25 TRAIN-fixture actor/value pairs for articles 2–5: two different original source fact orders, both queried sides, deterministic value swap by article parity and alternating question rephrasing `What did ... carry?` versus `Which item did ... carry?`. These 16 examples were sealed in the original native harness before model run and are **not S21 TEST**. Gold source occurrence annotations used solely for read-only rank, positive sparsemax and greedy verification, never gradient, training target or chosen causal intervention.

## Original native NTP after 128 steps

| Native original AdamW condition | 2-prompt article0 original TRAIN NTP | 8-prompt article0 balanced TRAIN NTP | Article1 heldout original NTP | Four ordinary-text heldout original NTP | 16 novel-context original NTP |
|---|---:|---:|---:|---:|---:|
| Matched zero-gradient | 4,428,874 | 17,601,860 | 16,080,924 | **5,227,190** | 33,208,542 |
| Original unbalanced 2-prompt copy credit | **2,628,026** | 9,963,971 | 12,298,217 | 5,228,549 | 21,973,051 |
| **Balanced 8-prompt copy credit** | 2,628,762 | **8,699,869** | **11,981,441** | 5,228,570 | **21,503,023** |
| Counterbalanced gradient reversal | 4,419,757 | 17,573,663 | 16,066,674 | 5,224,072 | 33,569,288 |

Balanced copying clearly outperforms unbalanced copying on the counterbalanced original 8-prompt TRAIN objective (−1,264,102 native loss units), article1 eight-prompt exposed holdout (−316,776) and novel-context NTP (−470,028). Original two-prompt TRAIN loss changes by only +736 relative unbalanced. The balanced arm beats original reversed credit on balanced TRAIN NTP. **Ordinary unrelated-text heldout worsens +1,380 against zero**, and +21 compared with unbalanced, failing the preregistered nondegradation criterion even while source-domain NTP improves. The reversed credit improves unrelated ordinary-text NTP versus zero, an adversarial observation that bars general-learning claims.

## True native source election and reciprocal heldout behavior

| Native original exposed 16-context first-head measurement at step128 | Zero | Unbalanced copy | Balanced copy | Balanced reversal |
|---|---:|---:|---:|---:|
| Gold source full rank1 | 0/16 | 4/16 | **7/16** | 0/16 |
| Gold source top8 | 8/16 | 14/16 | **15/16** | 0/16 |
| Gold strictly positive sparsemax | 0/16 | 10/16 | **10/16** | 0/16 |
| Greedy correct next-token | 0/16 | 2/16 | **2/16** | 0/16 |
| Complete reciprocal rank1 episodes (all exposed source pairs) | 0 | 0 | **2** | 0 |
| Complete reciprocal strictly positive support episodes | 0 | 2 | **2** | 0 |
| Complete reciprocal correct greedy episodes | 0 | 0 | **0** | 0 |

*Crucial split:* balanced-copy rank1 improves, and reciprocal rank1 occurs twice **on original article0 exposed contexts**, not as general heldout article1 reciprocal inference. In original article1 exposed eight prompts, no pair is correct greedy on both sides. The *two* exposed 16-context greedy successes under both copy arms still lie on **article0, non-reversed fact order, queried side0**, under both value swaps. Thus the model has learned some relative geometrical source-scoring behavior but **does not yet resolve the presentation-order shortcut in output generation**.

**New 16-context evaluation:** unbalanced native copy credit achieves **7/16 gold rank1, 16/16 gold top8, 9/16 gold positive sparsemax and 2/16 correct greedy answers**. Balanced copy credit achieves **7/16 gold rank1, 16/16 gold top8, 10/16 gold positive sparsemax and 3/16 correct greedy answers**. The novel balanced greedy successes are fixed cases (article2 reverse order, side1; article3 normal order side0; article5 reverse order side1) covering both orders and sides, but **not enough to prove invariance or transferable content binding**. Both lexical rephrasings are represented, but no complete reciprocal greedy pair. A model can improve original NTP and some individual source rankings while still relying substantially on presentation and token-frequency structure.

### Preregistered gates

- **Integrity and independent audit: PASS.** Four native model arms ×128 optimizer steps; full 8-source-train and 8 article1 eval; novel 16 panel generated before run; exact original NTP; source-key lag and no source-address training; one sealed original receipt.
- **Correct TRAIN descent versus reversed gradient: PASS.** 8-prompt correct original NTP 8,699,869 vs reversed 17,573,663.
- **Article1 heldout NTP improvement: PASS.** Balanced 11,981,441 better than zero 16,080,924 and unbalanced 12,298,217.
- **Ordinary-text heldout nondegradation: FAIL.** Balanced 5,228,570 worse than zero 5,227,190.
- **Strict heldout article1 reciprocal rank1/positive AND greedy: FAIL.** No complete article1 reciprocal correct greedy episode.
- **Novel-panel required 4/16 greedy and at least 8 positive: FAIL.** 3/16 greedy despite 10/16 gold positive; the required count and reciprocal conditions are not met.
- **OVERALL QUALIFICATION FAIL.** No semantic-language or inference capability promotion.

## Next independent experiment

**S50 recommendation:** focus on **source election versus answer readout**, not another large gradient amplitude sweep. At fixed frozen original copy-trained WQ/WK states created by the existing recipe, inspect **copy-head versus native hierarchical coarse/fine output** on every counterbalanced pair; test whether strictly gold-positive sparsemax and rank1 can coexist with wrong greedy answer due to target projection/readout bottlenecks. Construct original next-token-only, token-label-dependent **loss improvements under frozen counterbalanced contexts** without gold-source addresses; use ordinary-text heldout, complete reciprocal article1 and novel contexts. Avoid reinforcing the presentation-order shortcut by using source-gold injection or semantic rules. The evidence indicates geometric ranking is moving but original output decoding is not yet following it reliably.
