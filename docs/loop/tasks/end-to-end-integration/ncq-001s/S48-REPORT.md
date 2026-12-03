# NCQ-001S.48 | Why original NTP descent is not reciprocal source learning: read vs copy vs combined credit, inverse-token controls, and all-candidate causal attribution

**Scientific disposition: COMPLETED one pinned native Mac original-checkpoint experiment. Integrity PASS; mode-specific TRAIN NTP descent PASS for all three correct-target research modes; held-out ordinary-text nondegradation FAIL for all three; strict reciprocal contextual source-learning FAIL for all three; no model/checkpoint/optimizer promoted.** S48 exposes a specific contrast: **read-only credit makes prediction-loss progress while removing gold-source support; copy-only (and combined) credit lowers loss substantially and activates source support but remains presentation-order-biased and fails reciprocal inference.**

## Preregistration, original model and protected invariants

- Protocol `S48-ORDER.md` committed **before code** at original `58acbdf58`, native Rust harness pinned **before the first frozen checkpoint run** at `aad704362` in isolated `ncq/001s48-credit-attribution-20261203` research worktree based on S47 pinned head `bd67bcb5f` (parent PR #4446), with S46 protected PR #4444 pending at registration. Preserve source/evidence content across any future base rebase.
- Original UORBFY04 model SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` and tokenizer `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`, checked by original binary and independent audit. **Sealed S21 TEST unopened**; no model checkpoint saved. Native production forward, hierarchical coarse/fine NTP loss, top8, integer sparsemax, original AdamW and tokenizer code unchanged. No actor/grammar rules, source-address oracle updates or transformer/softmax fallback.
- Original native library **139/139**, standalone S48 harness **2/2** passed before **one** pinned native release model experiment. Original process exited **0**, writing **650 immutable JSONL receipts** `s48/evidence/native-once.jsonl`, SHA256 `8eaa27946b462d263553e23fd579341d9d136c61b23a7408eda0a852d44de75d`. Independent `s48/analyze.py` passed, summary SHA256 `80df22a3282aef6ddffd427f7bb4b0f58ab235105d549236fb0ad46932874d32`. No after-result direction, hyperparameter, prompt or model tuning and no rerun.

## Strict native next-token training and inverse controls

From identical frozen original checkpoint and fresh native optimizer states, compute original research-only S36 loss-derived WQ/WK gradients with **three** modes `read_only`, `copy_only`, `combined`; two *next-token target* assignments `correct` and deliberately `exchanged` value token (negative control, **never a source-address label**); both gradient descent and reversal. **12 independent 128-step original full native AdamW arms** plus **one full-model zero-gradient AdamW**, exactly `lr_q8=512,wd_shift=20,eps16,seed48`, with sparse_skip and learn_pkm_keys true. The original next-token-derived gradient was computed **once from the frozen model** and fixed through all 128 steps. All gradients outside shared WQ/WK zero. Original ordinary NTP WQ/WK backward remained **0 nonzero**. Original correct/exchanged gradient SHA256 differed in each S36 mode, demonstrating genuine target dependence at the gradient level, *not* reliable target-conditioned semantic binding. Each arm's original TRAIN source rank/positive/top8 and exact coarse+fine true NTP loss were measured at steps `0,8,32,128`, original article1 and ordinary-text final-token losses at step128, all original 16 exposed replays at final.

Original two historically exposed S25 article0 final-next-token TRAIN prompts, no source addresses used in gradients. All 14 other S25 context/order/swap variants, including the 8 article1 examples, evaluated without training. Four independent short ordinary-text final-token examples are held out. All S25 gold/rival source occurrences appear in **measurement only**.

### Step128 genuine original NTP comparison

| Fixed native AdamW arm | Original correct TRAIN NTP | Article1 correct NTP aggregate (held out) | Ordinary-text final-token NTP aggregate (held out) |
|---|---:|---:|---:|
| Zero-gradient control | **4,442,122** | **16,060,627** | **5,226,804** |
| Read-only correct-target descent | **4,437,390** | 16,060,415 | **5,227,751** |
| Read-only correct-target reversal | 4,439,907 | 16,054,652 | 5,226,060 |
| **Copy-only correct-target descent** | **2,632,561** | **12,487,352** | **5,227,833** |
| Copy-only correct-target reversal | 4,432,816 | 16,046,511 | 5,222,787 |
| **Combined correct-target descent** | **2,632,552** | **12,485,936** | **5,227,799** |
| Combined correct-target reversal | 4,432,830 | 16,046,550 | 5,222,827 |
| Copy-only deliberately exchanged-target descent | 2,813,189 | 12,479,526 | 5,228,826 |
| Combined deliberately exchanged-target descent | 2,813,189 | 12,479,525 | 5,228,826 |

Read-only correct-target descent improved original TRAIN loss **4,732** units versus zero, chiefly through coarse-head loss −3,575 and fine-head −1,157. But it expelled the historical gold source from original top8 across **all 16** exposed prompt contexts, with zero gold positive sparsemax and zero correct greedy next-token answers.

Copy-only correct-target descent improved correct TRAIN NTP **1,809,561** versus zero, and original article1 heldout NTP **3,573,275**. Coarse contribution −965,108 and fine −844,453 account exactly for the full TRAIN improvement. Combined credit produced nearly the **same** behavior (TRAIN improvement 1,809,570, article1 improvement 3,574,691). The large original NTP reduction is a real objective result under original native trained WQ/WK, **not** a synthetic surrogate loss. But ordinary-text heldout slightly worsened in both arms (copy +1,029, combined +995) and strict reciprocal source binding remained absent. This fails the preregistered full learning gate despite the large numerical objective descent. Reversed-gradient copy/combined arms also had **better** ordinary-text heldout scores than their descent arms.

### Sparse source and greedy serving: *active copying is not reciprocal binding*

| Original exposed 16 native first-head serving observations | Zero | Read-only correct descent | Copy-only correct descent | Combined correct descent |
|---|---:|---:|---:|---:|
| Correct historical source rank1 | 0/16 | 0/16 | **4/16** | 4/16 |
| Correct source in top8 | 8/16 | **0/16** | **14/16** | 14/16 |
| Correct source strictly positive sparsemax weight | 0/16 | **0/16** | **10/16** | 10/16 |
| Greedy correct next answer token | 0/16 | 0/16 | **2/16** | 2/16 |
| Strict reciprocal correct-source rank1 episodes on article1 | 0 | 0 | **0** | 0 |
| Strict reciprocal correct greedy-answer episodes on article1 | 0 | 0 | **0** | 0 |

The **two** correct greedy answers under copy-only/combined both occurred on exposed article0, **non-reversed fact order, queried side0 (first fact)**, under both value-swap assignments. Other queried sides, inverse order and all article1 contexts remained greedy-incorrect. Thus the observed successes can be explained by **presentation/order preference**, not robust relational actor/value understanding. There is no evidence that the learned system generalizes reciprocal source binding to the different article.

The deliberately **exchanged-next-token** copy/combined gradient arms produced nearly identical original 16-prompt source patterns (**4 rank1/16, 14 top8/16, 10 positive/16, 2 greedy/16**) and substantial improvement even against the original **correct** target's NTP loss. This is a decisive adversarial warning about target-conditioning specificity: gradients differ by token label, but similar output/source behavior can arise under contradictory target assignments. It is evidence *consistent with* a structural/position or copy-frequency shortcut, not a proof of any particular hidden mechanism.

## Original-loss causal memory intervention: *all candidates*, no gold-address selection

At step128, the original `research_native_target_loss_probe` measured full original coarse/fine next-token loss after perturbing **every visible causal head0 KV occurrence**, not a gold-selected memory entry, for each of the original two TRAIN queries in four frozen/updated model states: matched zero, read-only correct descent, copy-only correct descent, combined correct descent. At each model/query, select dimension `argmax |q_d|` using the model's actual query, independently of token/source identity. Original score budget `4 × 2^15` converted through original integer Q18 query-key score scaling, key cap `2^25` and legal native activation clamp; exactly **two symmetric key perturbation signs** per candidate. The candidate's source role (historical gold/rival/other) is **assigned to the receipt after the intervention solely for analysis**. Every full native total loss and original coarse/fine breakdown was computed by **unchanged original native forward**, and parity with `accumulate_sequence_grad` held for all native checkpoint probes. No candidate address was injected into training.

**252 complete candidate/arm/query receipts**, including exactly one gold, one rival and every other visible occurrence per model/query pair (2 gold, 2 rival, 59 other for each model arm). Causal response examples:

| At step128, original +score intervention | Gold candidate real-NTP loss response | Rival candidate real-NTP loss response | Other candidates |
|---|---|---|---|
| Zero original AdamW | 2/2 gold '+' lowered true native loss | 2/2 rival '+' also lowered loss | 47/59 '+' lowered native loss |
| Read-only descent | 2/2 gold '+' lowered loss | 0/2 rival '+' lowered loss | 15/59 '+' lowered native loss |
| Copy-only descent | 1/2 gold '+' lowered loss | 0/2 rival '+' lowered loss (one rival '−' lowered loss) | 10/59 '+' lowered native loss |
| Combined descent | 1/2 gold '+' lowered loss | 0/2 rival '+' lowered loss | 10/59 '+' lowered native loss |

These results show **candidate-specific causal sensitivity of actual prediction loss**, but not a stable, general source-gold winner. For copy-only, gold source activations gain positive mass in 1/2 TRAIN examples; the same +score perturbation also activates rival mass in 1/2 and 29/59 other candidates. The effect is not gold-selective, and the large perturbations are ephemeral memory-space interventions, not updates of trainable parameters. The coarse/fine loss and candidate-score signs were audited without using gold source annotations to choose or train the perturbation.

## Independent audit, explicit gate decisions and next experiment

One original release run exited0 and yielded **650 immutable JSONL receipts**: `input_seal=1,original_gradient=1,surrogate_gradient=6,checkpoint=52,train_source=104,replay=224,causal_candidate=252,causal_coverage=8,integrity_gate=1,learning_gate=1`. Independent `s48/analyze.py` rechecked original input SHA256, fixed 13×128 optimizer trajectories and 4 scheduled checkpoints, all 13×16 original serving replays plus frozen control, every original coarse/fine/total NTP parity, all 252 all-causal-candidate signed interventions, role classifications, support transitions, per-mode reversed and inverse-target controls, held-out original NTP and strict reciprocal gates. Summary SHA256 `80df22a3282aef6ddffd427f7bb4b0f58ab235105d549236fb0ad46932874d32`. The auditor does **not** independently rederive the native full butterfly backward or prove statistical unbiasedness.

**Full learning qualification: FAIL for read-only, copy-only and combined.** Both copy and combined pass only their original TRAIN objective criterion; both fail ordinary-text nondegradation and heldout strict reciprocal source gate. No trained checkpoint, optimizer or semantic-inference shortcut promoted.

**Recommended S49 (not implemented here):** isolate *presentation-position invariance versus source-content invariance* under native **copy-derived credit**, with label-blind procedural counterbalanced sequences rather than actor-specific grammatical rules. Register independent unseen sequences with source facts reordered, distractors inserted, value swaps and query lexical surface changed; train on ordinary original NTP only; assess **counterfactual source copying when correct source position changes**, with strict reciprocal and ordinary-text nondegradation, and separate copy-head source mass from hierarchical readout loss. Mechanism must remain general and based on original sparse geometric operations, not hardcoded source addresses, actor/grammar rules, or transformer/softmax fallbacks. Do not tune by exposed 16 results or open S21 TEST.
