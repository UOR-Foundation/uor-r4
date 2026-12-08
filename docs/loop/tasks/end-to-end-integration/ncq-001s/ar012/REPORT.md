# AR-012 REPORT | Genuine next-token Q8 selector training moves local loss, not generated language

**Disposition: COMPLETE ORIGINAL MAC CPU DEVELOPMENTAL EXPERIMENT. Learning and credit instruments PASS; strict gradient-unseen genuine generated-answer qualification FAIL on both seeds.** No production model artifact changed, no source-index supervision, no banned nonlinear or dense operator, no sealed S21 TEST use or GPU milestone claim.

## 1. Failures and disqualifiers first

1. **Zero correct native generated next-BPE answers on any relational evaluation.** With two different learned geometric frame selectors, original frozen identity and fixed-frame controls, all 24 strict historical gradient-unseen actor queries yield **0/24 correct next-BPE**. All 8 extra actor queries yield **0/8**. The native reference `research_native_frame_greedy` accepts **no target** and uses the original coarse/fine/actual copy/cursor readout after selecting a Q8 frame, so this is not an artificial margin check.
2. **Simple fixed frame 2 beats both learned models on heldout next-token loss.** STRICT24 original frozen identity loss **50,590,742**; fixed frame2 **42,584,612**; learned seed5 **47,217,463** and seed13 **46,784,941**. EXTRA8 original identity **16,502,304**; fixed frame2 **14,463,480**; seed5 **15,481,370**, seed13 **16,438,255**. This is a clear generalization/control failure even though learned training loss decreases.
3. **No reliable correct relational source election.** STRICT actor-source correct choices: original identity and fixed frame2 **12/24**; learned seed5 **8/24**, seed13 **13/24**. Reciprocal source pairs: frozen **0/12**, learned seeds **1/12 each**. Extra actor6 reciprocal results **2/4** for both learned seeds, against frozen and fixed-frame2 **0/4**, but **0/8 generated correct next-BPE** persists. A small change in score rankings does not establish a useful language model.
4. **Ordinary-language preservation fails for seed5.** Its original ordinary4 loss rises **5,223,954→5,871,293** (+647,339) and ordinary16 **25,256,176→25,892,091** (+635,915). Seed13 preserves ordinary4 **5,219,608** (−4,346) and ordinary16 **25,242,009** (−14,167), but fails required relational generated-answer qualification. The shuffled-credit control fails ordinary4 too.
5. **Not fresh-blind or statistical qualification.** Historical strict identities1,4,5 and extra6 were not used by this unit's training, but were studied in earlier research program units. No two-seed GPU qualification, ≥200 fresh identities, GPU/WASM parity, new phrasing or multi-token conversation. The original checkpoint remains frozen; the learned research-only 8×4 prototype does **not** represent trained UORBFY04 weights.

## 2. The native learner, not a retrospective oracle

- Research-only Rust selector `src/selector.rs` takes **only original causal Q64**, obtained from a pre-final-token original native session via `model.research_gate_counterfactual(token,&before,layer0,sham)` without the future target. It folds sixteen consecutive native 4D quaternion lanes to one four-coordinate signed integer geometric statistic: `x[d]=(sum(q[4j+d]) + 8) >> 4`. There are no actor names/IDs, source addresses, physical writer rank, target tokens, or future target values in its feature.
- The selector holds **8×4 native signed integer prototype coefficients**, one local 4D routing dot per Q8 candidate. It chooses the highest local dot, deterministic lower-frame-index tie. This bounded quaternion-lane route uses only signed integer sums/multiplications (32 local coefficient coordinates), **no dense dimension-square product, softmax or normalized exponential**.
- Genuine prediction credit uses the ORIGINAL AR-011 **24×8 full native next-BPE target loss matrix**, SHA256 `1689d6f7fa36cfea41338c8aaa30246622922e82b152802ec6191254a908de90`. The target value enters only into candidate native loss data during training. At each training row, the predictor chooses `f_pred` from x alone; it compares the original integer loss of the predicted frame to the **lowest actual loss frame**, and performs a bounded signed update to their 4D prototypes by a step proportional to `(L_pred−L_best)>>16`, clamped 1..16. This is **finite candidate native next-token credit**, not original smooth backpropagation through hard Q8 argmax. It does not train a gold-source-address router.
- **Four** deterministic online passes over the same 24 original TRAIN article0,2,3 historical actor queries, seed5 and seed13 independently, 65 and 64 real prototype updates respectively. Shuffled-credit seed5 (candidate-loss association rotated independently of actual geometry), no-update seed5 and constant identity/frame2 are controls. Every credit update and full 8×4 prototype state is in original evidence.

### Actual frozen TRAIN24 training loss

| Training-only state | Original next-BPE loss sum | Updates |
|---|---:|---:|
| Original fixed identity frame0 | 49,505,138 | none |
| No-update seed5 / constant frame2 | 45,404,329 | 0 |
| **Learned seed5** | **43,753,977** | **65** |
| Learned seed13 | **45,006,852** | 64 |
| Shuffled-credit seed5 | 50,411,668 | 65 |

Training improvement versus the strong constant-frame2/no-update baseline is **1,650,352 (3.635%)** for seed5, and **397,477 (0.875%)** for seed13. These are genuine *training-panel* loss changes resulting from the learned frame choices, **not** a new UORBFY04 checkpoint, nor evidence of actor-source reasoning. The loss-based training oracle is a legal training-credit source only because it never becomes a feature or inference-time lookup. The model chooses frames from causal x alone at evaluation.

## 3. Gradient-unseen identities: real source and real generated next BPE

All rows were executed natively from the unchanged original V4 checkpoint. Each original prefix was checked per token between `ButterflyV4Prepared::step_greedy` and `ButterflyV4Model::step` for exact greedy/coarse/fine hidden/carry/KV equality. A copied pre-final native session produces causal query Q64 and the selector's geometric four coordinates. The same research-only native read applies the chosen Q8 frame at the original final input token; original all-source scoring, top-eight/sparsemax, KV value combine/cursor, copy votes and coarse/fine native head remain in place. Native next-token loss and target-free greedy are independently requested for each chosen frame; original source keys are unchanged and saved, including exact writer `entry_step` provenance. No source-address label enters the model or routing function.

| STRICT24 condition | Frozen identity | Fixed frame2 / no-update | Learned seed5 | Learned seed13 |
|---|---:|---:|---:|---:|
| Native next-BPE loss | 50,590,742 | **42,584,612** | 47,217,463 | 46,784,941 |
| Correct actor source /24 | 12 | 12 | 8 | **13** |
| First physical source preferred /24 | 24 | 24 | 12 | 19 |
| Reciprocal actor-source pairs /12 | 0 | 0 | 1 | 1 |
| Correct **generated** next-BPE /24 | **0** | **0** | **0** | **0** |
| Correct second-physical-fact generated /12 | 0 | 0 | 0 | 0 |

| EXTRA8 original article6 condition | Frozen | Fixed frame2 | Learned seed5 | Learned seed13 |
|---|---:|---:|---:|---:|
| Native next-BPE loss | 16,502,304 | **14,463,480** | 15,481,370 | 16,438,255 |
| Correct actor source /8 | 4 | 4 | 4 | 5 |
| Reciprocal actor-source pairs /4 | 0 | 0 | 2 | 2 |
| Correct **generated** next-BPE /8 | 0 | 0 | 0 | 0 |

This identifies a crucial *decoupling*: increasing geometric source reciprocity does not necessarily change or correct the actual hierarchically emitted token. The original model's copy gate, cursor and coarse/fine readout must be investigated directly before any further selector training is justified.

## 4. Independent ordinary4 and ordinary16 preservation

| Native correct-next-BPE loss | Frozen identity | Fixed frame2 | Learned seed5 | Learned seed13 |
|---|---:|---:|---:|---:|
| Original ordinary4 | 5,223,954 | 5,875,483 | **5,871,293 FAIL** | **5,219,608 PASS** |
| All ordinary16 | 25,256,176 | 25,896,250 | **25,892,091 FAIL** | **25,242,009 PASS** |

The original ordinary4 phrases are the existing S44 heldouts; additional twelve original S59 snippets are included in the same preserved `ORDINARY[16]` array and are evaluated using their last actual BPE target. Ordinary16 is **ordinary4 + ordinary12**, not a different sample length. All four negative/positive decisions are deterministic integer loss comparisons, not population generalization. In this sample the native generated last next-BPE is incorrect for all 16 ordinary controls across these arms, so no language competence claim is inferred from their lower loss.

## 5. Independent verification

- One original native Apple Silicon CPU full run + a second native full run after adding complete source-key receipts, with **344 JSONL records**, **267,520 bytes**, SHA256 `b3b78341266080bb26a0c065248b497987c6807fa2bb8e97ebcd9db76f8c42f9`. The first and second runs match **semantically on all 344 records**, after removing only the 48 added `source_actor_keys64` forensic arrays. A third preregistered single original strict-row native replay after final code formatting matched the original input seal, all 288 deterministic training-credit and 4 prototype summary receipts, and exact selected native loss/source/greedy output **byte-identically**, SHA256 `d1b3f0eca0e823966a1514774f498e9b8db8ae5d3696c5c36c12768632fc2b8f`.
- Separately authored Rust saved-only auditor reruns the **288 integer prototype credit updates** from the immutable AR011 24×8 real loss panel, reconstructs **all four seed/shuffle/no-update 8×4 states bit-identically**, verifies every current Q64→4D fold and 288 frame choices, and independently recomputes **384 native physical source score cells** from the saved original physical source keys and selected Q8 rotated queries. It recomputes native source correctness, pair reciprocity, generated-token exact equality against the known BPE, original frozen greedy identity, and ordinary loss sums. `evidence/independent-audit.jsonl` SHA256 `9e7999726a96c354d9ed1d5fa64516fcc451cbf00aa25b6f04d95716ae12b9ab`, verdict **PASS**.
- A separate original native library test suite **139/139 PASS**, new standalone selector tests **2/2 PASS**, production native build with `--no-default-features` **PASS**, and native research-enabled compilation **PASS**. Only the research-only `ButterflyV4Model::research_native_frame_greedy` method is added to original monolithic native source, behind `butterfly-research`; original serving `step`, codec, tokenizer and learned model artifact are unchanged.
- The saved-only auditor cannot independently reconstruct the original learned model's final coarse/fine token decoder without reopening the checkpoint; its original native greedy outputs come from the original reference code, and the baseline frame0 is cross-checked against the independently optimized prepared path on every token. An audited record does **not** replace a fresh-context independent exact-head design reviewer.

## Verdict and next nonsequential move

**AR-012 succeeded at demonstrating a causal integer frame-selector parameter update from genuine next-token credit, and failed at the crucial transfer/integration requirement.** More of the same candidate-credit epochs is not justified by these data. The difference between source-election improvements and actual generated BPE correctness is now the higher-leverage bottleneck.

**Recommended AR-013, not performed here:** Inspect the exact native causal path from per-head sparse source picks/weights and advancing-copy cursor through copy-vote projection, coarse/fine gates and admissible token selection. Under identical frozen query and source keys, compare native copied-source candidate contributions against the original coarse/fine head decision in a bounded, feature-gated research trace with unchanged model and no gold source-address intervention. Identify which original integer operator suppresses the selected source before the actual next token, and run a null/positive native source-geometry control. No more router optimizer sweeps until this exact output-path bottleneck has a falsifiable cause, and no milestone promotion until fresh identity transfer, actual reciprocal generated answers, ordinary4+16 preservation and GPU parity pass.
