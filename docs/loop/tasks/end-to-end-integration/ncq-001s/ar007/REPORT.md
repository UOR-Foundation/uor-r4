# AR-007 REPORT | Next-token relational margin credit fails to transfer into reciprocal retrieval

**Disposition: ORIGINAL NATIVE CPU DEVELOPMENTAL EXPERIMENT COMPLETE, integrity PASS; strictly heldout relational source choice and greedy second-fact answer FAIL for all three credit arms. No trained checkpoint or runtime promoted.**

## Negative findings first

1. **Zero actual strict-heldout reciprocal source-election episodes.** The original frozen model and each of three original `CopyOnly` next-BPE gradient arms yielded **0/12** correctly reciprocal source-key decisions and **0/12** correct native greedy BPE for the second physical fact on historical exposed strict gradient-heldout actors. First physical key wins **24/24** strict questions in all four states; first-fact original greedy also **0/12** each. Source preference remains tied to physical order, not actor identity.
2. **Prediction credit is not coherently improving the reciprocal margin.** Under exactly one native WQ/WK AdamW step per arm, the *raw* reciprocal feasibility margin `D − |B|` improves versus frozen on **4/12** strict pairs in balanced24, **1/12** in first12, **5/12** in second12. The rest **8/12**, **11/12**, **7/12** get worse. **No pair crosses the positive raw reciprocal feasibility threshold**. The strict median `|D/B|` changes from frozen **0.0328824** to **0.0327412**, **0.0327096**, and **0.0328060**, respectively. These are actual 64D integer WQ/WK vectors analyzed read-only, not scores used by serving.
3. **Original four-sentence ordinary-language preservation fails in every arm:** summed original next-token native loss rises **5,223,954 → 5,223,964** balanced (+10), **5,223,961** first-focused (+7), and **5,223,966** second-focused (+12). All three improve the original expanded16 sum by a small amount, but that does **not** erase failure of the separately registered ordinary4 nondegradation bar.
4. **No new blinded identities, no model promotion, no multiple seeds.** Historical fixtures are excluded from this specific gradient update but have appeared in prior program work; this small one-step CPU diagnostic cannot certify generalization or disprove the existence of a useful future geometric relation learner.
5. **A finite parameter update is not a measured infinitesimal derivative.** This experiment tests real discrete native update effects on a frozen model. Raw integer `D−|B|` is a feasibility diagnostic, not the exact `kv_score` winner or a differentiable serving target. Claims of analytical Jacobian, learned contextual invariance or a causal root would be unsupported.

## Frozen inputs, heldout separation and controls

- Branch `ncq/ar007-predictive-relational-credit-20261204` based on AR-006 `dbb39d88e`, stacked on AR-006 PR #4466, AR-005 #4465, AR-004 #4463, AR-003 #4462, AR-002 #4460, S.59 #4459. Canonical `main` and every other lab branch remain unchanged.
- Exact frozen `UORBFY04` original checkpoint SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`, matching `ByteBPE` tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`; original checkpoint bytes roundtrip without loss. Original copies remain on Wick.
- TRAIN24 historical actor articles0,2,3 (2 source orders × 2 value swaps × 2 question actors). STRICT gradient-heldout24 articles1,4,5, extra8 article6. All previously exposed at program level; the strict and extra actors do **not** participate in the current arm's update. Reserved S.21 TEST NEVER opened.
- Native original `ButterflyV4Prepared::step_greedy` and `ButterflyV4Model::step` are compared **on every token** of all evaluated prompts (greedy, coarse/fine hidden states, carry and exact memory). Keys are located via original physical `entry_step` and checked against prior-step original `W_K` projection; same-passage actor query pairs must have exact identical original source keys. The original native token assignment, key-writing positions, read selection, top-eight/sparsemax and output scoring remain unchanged.

## Three original bounded WQ/WK update arms

Original native `PredictionCreditMode::CopyOnly` is driven solely by true next-token target BPE and its exact native masked loss, never gold memory source addresses. All arms start from byte-identical frozen model and fresh optimizer moments. The WQ/WK gradient is divided toward zero by its own number of examples (24, 12, 12) before exactly **one** original `apply_research_source_wq_wk_step` with `lr_q8=512`, `wd_shift=20`, `eps=16`, seed7. The optimizer touches only WQ/WK, with all other original parameter state byte-identical aside from the step counter. No trained checkpoint saved.

| Arm | Actual original masked next-BPE credit panel | TRAIN loss sum (before update) | Changed native WQ/WK coordinates |
|---|---|---:|---:|
| Balanced24 | All 24 TRAIN questions | 49,505,138 | 18,816 |
| First12 | 12 TRAIN questions requesting physically first fact | 24,276,304 | 18,831 |
| Second12 | 12 TRAIN questions requesting physically second fact | 25,228,834 | 18,819 |

All raw WQ and WK gradients contain **10,176 nonzero coordinates each out of 11,264** before and after mean normalization. These results show native learning signal and parameter reachability. They do not show useful relational transfer.

### Native head0 source preference and generated output

| Original model | STRICT physical first wins /24 | STRICT correct actor source /24 | STRICT reciprocal /12 | STRICT second-fact correct greedy /12 | Read-only median \|D/B\| |
|---|---:|---:|---:|---:|---:|
| Frozen | 24 | 12 | 0 | 0 | 0.0328824 |
| Balanced24 | 24 | 12 | 0 | 0 | 0.0327412 |
| First12 | 24 | 12 | 0 | 0 | 0.0327096 |
| Second12 | 24 | 12 | 0 | 0 | 0.0328060 |

The original TRAIN24 also remains nonreciprocal in **0/12** paired episodes and **0/12** correct second-fact greedy for all arms (original source first wins 23/24). On extra identity6, first wins **8/8** and no correct reciprocal pair or second-fact greedy appears. No native correctness improvement can be claimed from geometric margin-only movement.

### Actual source-margin geometry

For fixed physical sources with native actor-specific reader queries `q0,q1` and keys `K0,K1`, independently compute `2B = (q0+q1)·(K0−K1)` and `2D = (q0−q1)·(K0−K1)` using signed integer arithmetic. Define `2M = 2D − |2B|`. A positive M is a necessary condition for both queries to rank their actor-associated physical source correctly under the *raw* dot geometry. Native integer `kv_score`, sparse positivity and greedy predictions are separately measured from the genuine unchanged model.

| Arm | STRICT pairs with M better /12 | STRICT with M worse /12 | STRICT new positive M | STRICT correct second-source native score margins increased /12 |
|---|---:|---:|---:|---:|
| Balanced24 | 4 | 8 | 0 | 4 |
| First12 | 1 | 11 | 0 | 1 |
| Second12 | 5 | 7 | 0 | 5 |

No arm gives even one positive reciprocal feasibility margin or one correctly reciprocal native source score pair. The first-focused credit is particularly misdirected for the reciprocal margin, but this *single-step* result cannot support a general failure claim about all training schedules.

## Ordinary-language controls

| Original heldout aggregate | Frozen | Balanced24 | First12 | Second12 |
|---|---:|---:|---:|---:|
| Ordinary4 NTP | 5,223,954 | 5,223,964 | 5,223,961 | 5,223,966 |
| Ordinary16 NTP | 25,256,176 | 25,256,128 | 25,256,131 | 25,256,123 |
| Ordinary4 preservation | Reference | FAIL | FAIL | FAIL |
| Ordinary16 preservation | Reference | PASS | PASS | PASS |

These are deterministic native next-token loss sums on the same four original S44 and twelve additional S59 original ordinary snippets, and are neither sampling variation nor population-level language scores.

## Original evidence, independent audit and limits

- Exactly one original native Mac CPU experiment with four original model states, 24/24/8 frozen and separately evaluated across three updated arms, original individual score/pair margin records and ordinary controls: **480 JSONL records**, SHA256 `595ce9d2ef1ddc86a6ed62e44387218bb0689a4b17b967098ee717cd3dc6a989`. Original program exited 0, frozen checkpoint and tokenizer validated.
- A separate Rust auditor parsing **only** original saved AR-007 receipts and the earlier AR-005 frozen evidence, without reopening the model, independently recomputed **448 real native integer `kv_score` values**, **112** same-passage physical fixed-key checks, **112** signed `B,D,M` paired records, **56** original frozen AR-005 baseline matches, **96** paired panel counters, **96** margin-change counters, the credit isolation flags and four- and sixteen-snippet preservation flags. Verdict: **PASS**; independent audit evidence SHA256 `ac2c2f3dda4a23ff4fd9e6fdf424dc10d5e8bb52d0a672a8786dc9ba693124f2`.
- Pure math/unique span native harness unit checks, native compilation and source-integrity evidence are kept alongside native receipts. The independent saved-record auditor does **not** reconstruct native BPTT or optimizer update; that was executed in the original native harness and explicitly restricted to WQ/WK state.
- No source-address gradient or actor grammar, no separately fitted gold-key operator, no changed production serving rule, no checkpoint saved, no S.21 TEST access or GPU qualification. The original model remains unchanged and all other research worktrees are preserved.

## Decision

The observed learning problem is not zero gradient, lack of native parameter updates, or absence of actor-dependent signal. **The sign and scale of real prediction-derived updates do not consistently improve the relational source margin across source contexts**, and the common physical-source bias continues to dominate. Simply steering WQ/WK along the existing masked next-token credit for one step, even when the training examples are balanced or explicitly second-fact-focused, is inadequate at this dose.

**Recommended AR-008:** Before another optimization sweep, compare the actual prediction-driven WQ/WK gradient *directions across matched actor/source-order counterfactuals* and measure gradient agreement in the writer versus reader frames. A context-robust geometric relation should yield aligned source-directed transfer instead of conflicting directions across source order. Use signed original integer gradient inner products and explicit first-vs-second source conditions; if gradients align only in a nuisance/position direction, seek a lawful actor-agnostic equivariant binding mechanism with next-token credit and independent genuine greedy transfer, not another bigger learning-rate or target-address reranker. This is an unexecuted future research proposal, not a promotion.
