# NCQ-001S.35 | Native next-token prediction gradient routing reveals answer-time geometric credit starvation

**Disposition: COMPLETED native experimental result. The original real end-to-end V4 next-token loss differentiates through the geometric WQ/WK reader under dense token supervision, but produces exactly zero WQ/WK adjoints from the final actor-conditioned answer alone in the registered exposed fixture. The answer-label signal therefore cannot teach source-selective query/key geometry on these examples.** A posthoc registered zero-gradient AdamW control proves that the observed WQ/WK weight changes after the full NTP optimizer step are identical to optimizer-only movement, not learned source discrimination. The separately registered full-sequence NTP control establishes that the KV path is *not universally disconnected*: WQ/WK obtain substantial, but answer-label-invariant, gradients from preceding language tokens.

This is a bounded original-model **gradient-flow and one-update study**, not a functioning geometric language model, a proof all training prompts are gradient-starved, or an independently held-out retrieval benchmark.

## Why this experiment was necessary

The earlier S23-S34 work repeatedly tested manually provided binding keys, stage-dependent geometric projections and actor-capture controllers. Those mechanisms sometimes improved familiar source matching but consistently failed transfer. A conventional autoregressive LM can instead learn internal binding computations from the ordinary next-token prediction error *if the actual training gradient reaches the relevant write/read parameters*. S35 tests that exact premise inside R4's existing native integer implementation, not a hypothetical attention surrogate.

The original V4 pipeline computes a hierarchical 64-coarse × 64-fine token prediction, mixes native sparse-KV copy votes into its token scores, and backpropagates through the original native copy/KV/residual/rotor path. We used `ButterflyV4Model::accumulate_sequence_grad`, `ButterflyV4Grad::zeros_for` with `g_kv.trunk=true`, and the exact existing `apply_adamw_step`. No production source or hyperparameters were changed. The frozen original V4 checkpoint was never overwritten.

## Original pre-registered S35 design and controls

Protocol `S35-ORDER.md` was committed before native executable or experiment at **c41f250fc**. The complete native executable and original literal actor/value roster were committed before the first native forward/gradient at **e2249acfe**. The original checkpoint SHA-256 was verified as `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`, and the tokenizer as `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`.

The corpus is the **historically exposed original S25 actor-pair 0/1**:
- TRAIN: Adela carried the arrow; Annika carried the balloon. Ask both actors, normal fact order and assignment, **two prompts**. Actor final BPE tokens deliberately collide; value words are single BPE tokens.
- Evaluation: six article0 counterfactual prompts covering reversed fact order and exchanged assignments, plus eight full actor/order/assignment prompts for the different (also previously exposed) Aurelia/Cordelia and barrel/baseball article. Sixteen total evaluated prompts including two TRAIN prompts; none is prospective hidden TEST.
- Every input uses the true original literal-role protocol and the normal assistant prefix. All visible source memory entries, original previous-token KV source-key lag, full first-head rank and top-eight/sparsemax provenance were checked natively.
- **Correct NTP arm:** append the original correct next *answer token ID* to the prefix, set only that last target-mask position to one, all preceding targets masked off.
- **Exchanged NTP arm:** identical prefix and mask, but append the partner actor's value ID as the supervised next token.
- **Disabled arm:** identical input shape but all target-mask positions zero, zero loss and no optimizer update.
- All active training examples are passed to the *actual original hierarchical token-prediction loss and BPTT*. A gold source *address* is never used by any NTP objective or optimizer.

For both active arms, accumulate native gradients over the same two prefixes, then apply exactly **one** full native integer AdamW step from the same original checkpoint with fixed lr_q8=512, wd_shift=20, eps=16, sparse_skip=true, learn_pkm_keys=true, seed35. The disabled arm does not call the optimizer. New trained parameter states exist only in-memory during the run, never as production checkpoints.

A **separate labeled source-address oracle diagnostic** (not an optimizer input) used the real source occurrences, original native WQ/WK caches and existing `source_credit/project_source_credit` to measure what source-discriminative gradient would look like at a selected first-head query. Its correct source hinge already had zero loss (margin satisfied). Intentionally directing its supervision to the *wrong* source produced loss29,080 and nonzero **10,035 WQ / 10,056 WK gradient coordinates**. That demonstrates the original geometric adjoints can be reached by explicit source-credit supervision even where the genuine answer-only NTP route produces no query/key credit.

## Main finding: actual answer-position NTP gradient

The native objective really supervised the two original correct (or swapped) answer tokens, verified by `supervised_tokens=2` each arm. Losses are **native integer loss units**, not independently calibrated log-probabilities.

| Original native gradient coordinates | Correct answer target | Exchanged partner answer | Disabled zero-mask |
|---|---:|---:|---:|
| Total NTP loss (integer units) | **4,443,709** | **4,344,194** | 0 |
| WQ geometric query projection nonzero | **0** | **0** | 0 |
| WK geometric key projection nonzero | **0** | **0** | 0 |
| WV geometric value projection nonzero | 11,031 | 11,020 | 0 |
| KV copy gate nonzero | 1,025 | 1,024 | 0 |
| Hierarchical coarse output head nonzero | 61,510 | 61,510 | 0 |
| Hierarchical fine output head nonzero | 127,375 | 124,562 | 0 |

The native answer-label gradients are emphatically **not globally zero**. Value-mixing, copy and token-head parameters receive learning signals. But **the current correct-versus-wrong answer error produces exactly zero gradient in both WQ and WK under this target-only objective**. Merely making the reverse-mode trunk flag true cannot compensate for zero source-selection adjoints.

The original frozen source had **0/16 full first-head rank-one true-source retrieval**, **8/16 in first-head top eight**, but **0/16 positive first-head sparsemax mass on the true source**. Even when the correct source was top-eight-ranked, it had no positive sparse mass. This is consistent with sparse-support starvation or integer-gradient quantization, but the experiment has not isolated which of sparsemax support, source competition, rounding/clamping or copy mixing is the dominant cause. Avoid declaring a single cause without a direct intervening control.

### One native optimizer update does not create a semantic relation

| First-head original source/answer measure | Frozen baseline | NTP correct update | NTP exchanged update | Disabled no-update |
|---|---:|---:|---:|---:|
| Full native source rank1 /16 | **0** | **0** | **0** | **0** |
| Strict reciprocal source rank1 contexts /8 | 0 | 0 | 0 | 0 |
| First-head source positive sparse mass /16 | 0 | 0 | 0 | 0 |
| Correct greedy first next answer token /16 | 0 | 0 | 0 | 0 |

These checks include the two TRAIN answers, the six same-actor source-order/value-assignment counterfactuals and the eight different-actor prompts. The correct and exchanged full native model weight hashes changed differently, proving non-geometric parameters had target-dependent updates, but **their WQ/WK geometry hashes were identical**.

## S35D: separate posthoc zero-gradient optimizer control

Only **after** the original S35 result, registered `S35D-ORDER.md` at **5c8b84ad7**, and committed its diagnostic native executable **before execution** at **edc79cfc7**. From the same original checkpoint, constructed all-zero original native `ButterflyV4Grad`, then applied the exact same one-step full native AdamW settings. It produced the exact post-update WQ/WK SHA-256:

`43d4995d1fd9b4b35e06b1cfa37eaacd82adb875fbba9266389c7a27a880b804`

This is **byte-identical** to the correct-answer and deliberately exchanged-answer NTP update geometries. Both differ from the initial geometric hash `512e5f6e2a25b9642d5b9c1186005709e0507e698b2114d789f124d31b53cd0a`. Therefore **the supervised answers had no effect on WQ/WK at this step; their movement is exactly reproduced by the native zero-gradient optimizer behavior**, including decay/rounding. A changed query/key parameter hash by itself is not evidence of learned relational geometry.

## S35E: separately registered full dense next-token supervision

One essential qualification: ordinary language-model training also supervises the preceding **passage and question tokens**, unlike our answer-only experiment. Only after S35's results did we register `S35E-ORDER.md` at **6cb5cd44e**, pin a second executable before evaluation at **f30f4dc83**, and run an independent original-native BPTT control on the *same original two prompt prefixes*. The original model was never updated in S35E.

For both CORRECT and EXCHANGED final answer targets, set the normal full-sequence teacher-forced NTP mask with all next-token targets enabled (except unused mask index0). Exactly **65 supervised next-token transitions** across both prompts per arm, original native BPTT, no gold source address.

| Full dense sequence NTP gradient | Correct answer at the end | Deliberately exchanged answer at the end |
|---|---:|---:|
| Native integer loss sum | **75,437,602** | **75,338,087** |
| Nonzero WQ coordinates | **10,176** | **10,176** |
| Nonzero WK coordinates | **10,176** | **10,176** |
| Nonzero WV coordinates | 11,235 | 11,231 |
| Nonzero KV copy coordinates | 1,025 | 1,025 |
| Nonzero coarse output head coordinates | 65,442 | 65,442 |
| Nonzero fine output head coordinates | 775,739 | 775,672 |
| **WQ/WK gradient coordinates differing between correct and exchanged answers** | **0** | **0** |

**This corrects a possible overstatement of the answer-only result.** The native WQ/WK pathway is **not globally disconnected** from R4's dense autoregressive objective: gradients clearly reach geometric query and key parameters from ordinary preceding-language prediction. However, the complete WQ/WK gradient vectors are **byte-identical under correct and deliberately exchanged final answer labels**. The dense model is learning something about the passage, but the *correctness of the final actor-conditioned answer* is not supplying a discriminative geometric source-address update in this experiment.

Mathematically, holding the prefix fixed, dense NTP loss decomposes as

[
mathcal L_{m dense}(P,y)=mathcal L_{m prefix}(P)+ell_{m answer}(P,y).
]

On the tested original native model, WQ/WK gradients are nonzero for the prefix part but zero for the final answer-only part:

[

abla_{W_Q,W_K}ell_{m answer}(P,y_{m correct})
=

abla_{W_Q,W_K}ell_{m answer}(P,y_{m exchanged})
=mathbf 0.
]

Therefore the dense WQ/WK gradients cannot distinguish these two answer labels, even though the dense **loss values and other parameter gradients differ**. This is **a measured equality for this frozen fixture**, not a theorem for all R4 contexts or model configurations.

## Independent evidence, exact hashes and limitations

- Pre-registered primary S35 protocol c41f250fc; original native executable e2249acfe, committed before executing BPTT. Source SHA256 **3e296ae1434e7cc138dccc7199515b289c63ec7b2a01a4e0bf82e6e5bb1d0ecf**.
- Native S35 first-run 71-row original receipt `s35/evidence/native-once.jsonl`, SHA-256 **bdb403a0bae97d1536fc4ecb14532d6389bce57099a8edf008e57474ff1621b5**.
- S35D posthoc protocol/code separately pinned before run and original zero-gradient native receipt SHA-256 **f4da4c6841f11c4354ba028823d48a4ce80829e1d3b6dcdcc220a6c4d3eba77e**.
- S35E dense NTP posthoc protocol/code separately pinned before run and full native gradient receipt SHA-256 **35d5fa68bcd154915a82436298471d6632ffe272df40d3a5469498c60a69bc5e**.
- `s35/analyze.py` is an independent read-only evidence validator; it checks the exact original S25 actor/value crossed labels, all 71 stage/arm/source records, native source-key lag, masked/disabled targets, original full native source ranks, correct vs exchanged/zero optimizer hashes, dense original gradient equality and the 16 original evaluation replay results. It does **not independently reimplement all V4 BPTT adjoints or native AdamW**, and makes no such claim. Exact saved `s35/evidence/INDEPENDENT-SUMMARY.json`, SHA-256 **8d6ad45bab2b404a66510a31029f314872aca61e65dad5dc8da956d8a159971b**.
- All Rust tests and independent audit pass. No training-only source-address oracle is ever passed to the original NTP loss or optimizer. Original model/source and tokenizer remain hash-identical; no production patch or original S21 reserved TEST opening.

**Scientific next experiment:** instrument a causal, integer-compatible **backward source-competition pathway** from the real next-token error through sparse read/copy into the previously unseen correct source keys, without giving the learner the answer's source address. Candidate tests include smooth or straight-through source-selection *backward only* while preserving the native sparse serving forward semantics, and exact finite source-score interventions. The first gate is to demonstrate **label-discriminative NTP WQ/WK gradients for correct vs exchanged answers**, then verify the update improves actor-disjoint reciprocal native source selection and self-fed answers/EOS. Do not train a new actor-boundary classifier as a workaround. S35 established a reproducible bottleneck, not yet the correct geometric learning rule.
