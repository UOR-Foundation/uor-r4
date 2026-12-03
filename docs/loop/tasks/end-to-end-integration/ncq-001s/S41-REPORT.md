# NCQ-001S.41 | Native objective-aligned geometric update calibration: all 36 local descent gates pass; original language credit still fails

**Disposition: COMPLETED pinned Mac-native task-independent audit with a positive general geometric optimizer-direction gate and a negative original next-token source-election gate.** The study makes no changes to production code, sparse serving, semantic language rules, original checkpoint, or tokenizer. Its scientific outcome is deliberately separated into (A) accurate geometric update direction when target gradients are available, and (B) failed answer-contingent source learning under the unmodified original next-token objective.

## Fixed registration, reproducibility and controls

- Research order committed before executable work at `850fb9a57`. Exact S41 native executable pinned before original checkpoint execution at `f14723abd`. Isolated S41 worktree `ncq/001s41-update-calibration-20261203` from merged-S40 canonical main commit `5896b6bdb`, with no concurrent worktree modifications.
- Original UORBFY04 model SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; original tokenizer `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`, both independently verified. Original S21 TEST remains unopened, and all optimized model copies remained ephemeral in RAM.
- All task-independent geometric trials used the original frozen model's **native KV WQ `ButterflyLinear`** (two sparse-form lifting butterflies with a Q12 diagonal), four independently seeded native `ButterflyLinear` teachers (seed 40–43 XOR 0xABCD), and the same 16 deterministic synthetic vectors with alternating amplitudes 1,024/16,384. No BPE, language labels, actor/source occurrence addresses, or oracle were supplied during geometric fitting.
- For each of three WQ parameter groups (`b_in.shears`, `diag_q12`, `b_out.shears`) and three fixed learning rates `lr_q8=[128,512,2048]`, the harness computed **one actual original full native AdamW step** starting from the identical frozen checkpoint for (i) real-gradient descent, (ii) exact gradient-sign reversal, and (iii) all-zero-gradient decay/rounding reference. Each arm had a fresh true native optimizer state, fixed `wd_shift=20, eps=16, sparse_skip=true, learn_pkm_keys=true, step_seed=41`. The actual loss after the update was recomputed using the **unchanged quantized native `ButterflyLinear::forward`**, never an algebraic gradient-only approximation.
- A distinct pre-optimizer four-coordinate/group/teacher finite-difference audit used exactly ±64 integer parameter increments on the *same* original objective and compared to the native butterfly backward gradient sign, without choosing coordinates based on results. Total: **48 probes**. This is a finite-step direction check, not proof that a rounded integer map has a global classical derivative.

## Fundamental result: the native geometric update direction is objective-aligned in this local experiment

| Original native actual squared-loss comparator | Result |
|---|---:|
| Positive gradient **descent** versus matched zero-gradient optimizer | **36/36 lower loss** |
| Positive gradient **descent** versus sign-reversed gradient optimizer | **36/36 lower loss** |
| Signed `g · Δθ` of original parameter coordinates under descent | **36/36 strictly negative** |
| Three different parameter groups with at least one genuine improvement | **3/3** |
| Four finite-difference probes per group and teacher | **48/48 evaluated** |
| Finite-difference gradient sign agreement | **46/48** |
| Median signed `g · Δθ` across 36 descent updates | **−168,701,949** |

All **12/12** matched comparisons within each of the three WQ parameter groups showed lower loss than both zero and reversed native update controls. All **12/12** per-learning-rate comparisons at 128, 512 and 2048 also passed. Fixed group-wise average squared-loss improvement over zero control increased with step size within this specific sampled range; that is **not** a universal guarantee or authorization to increase learning rates without a separate study.

| WQ group | Finite-difference sign matches | Descent better than zero | Descent better than reverse |
|---|---:|---:|---:|
| Input reversible butterfly shears | 16/16 | 12/12 | 12/12 |
| Q12 learned diagonal scales | 16/16 | 12/12 | 12/12 |
| Output reversible butterfly shears | **14/16** | 12/12 | 12/12 |

The two finite-step sign disagreements occurred only in output-butterfly shears: seed42 at coordinate1280, backward gradient +1079 versus central-difference squared-loss change −588,704; and seed43 at coordinate2560, backward gradient +346 versus central-difference change −141,046. Both were genuine original quantized forward comparisons, not implementation panics. These are local precision/difference-scale discrepancies. The integer forward can cross rounding boundaries across a ±64 parameter step; the original nominal continuous surrogate gradient is not an exact derivative of its discontinuous integer map. While this report isolates the source of disagreement, it **does not establish** which is the dominant cause without further scale/saturation/curvature tests.

A key limitation: the three tested groups are all **within WQ's locally isolated ButterflyLinear projection**. S41 does not establish that quaternion rotor transport, recurrent memory, normalization, sparse top-K election or the complete composed network follow similarly good gradient directions. Nor does it demonstrate manifold-aware optimization. The fixed synthetic teachers allow objective measurement but do not constitute language learning or semantic generalization.

## Original next-token phase, run only because both registered general gates passed

The preregistered geometry and direction gates both passed, so the exact original **unmodified native next-token** experiment was run. TRAIN used two **historically exposed S25 article0** final-answer-token examples, with normal token targets and 8 full native AdamW steps. The two original optimizer controls were (i) genuine NTP gradient descent and (ii) the complete native parameter-gradient sign reversal. The normal sparse geometric serving stack remained unchanged, and EVAL was the existing 16 **exposed, non-blind** S25 prompt grid (including the TRAIN pair and different historically exposed actor names) after every step. **No training-time gold source addresses, semantic actor binding gates, custom copy-vote surrogate, manually programmed linguistic operations, or S21 TEST access**.

| Genuine original native NTP | Step1 training loss sum | Step8 training loss sum | Step8 full source rank1 | Step8 greedy correct next token |
|---|---:|---:|---:|---:|
| Actual gradient descent | **4,443,709** | **2,166,783** | **0/16** | **0/16** |
| Sign-reversed gradient control | 4,443,709 | **8,889,568** | 0/16 | 0/16 |

Under legitimate label gradient descent, the first-head gold source appeared in the original top8 in **9/16** exposed prompts at step8, but held positive sparsemax mass in only **2/16**, and remained rank1 in **0/16**. WQ/WK joint gradient nonzero coordinates were exactly **0 at every descent step** with the registered two final-answer-only examples. The original model is capable of lowering language-model loss through other parameters, while the query/key geometry can remain without answer-specific credit.

Under reversed-gradient training, prediction loss grew dramatically, and WQ/WK gradients became nonzero only at step8 (**18,478 nonzero joint coordinates**) after the model had moved to a very different parameter state. This is not a contradiction: the original gradient was zero at the initial and legitimate descent trajectory's final-answer training queries, but **need not be zero for every possible model state**. The reversed-gradient branch is deliberately pathological and should not be interpreted as a successful mechanism for learning semantic source relationships.

**Interpretation:** S41 demonstrates the original native butterfly optimizer is not generally pointed uphill when provided with a valid local gradient, and the original NTP gradient is aligned with reducing its native NTP loss. But next-token loss reduction alone does **not** yield the desired emerging contextual binding on these small exposed examples. The bottleneck includes gradient reachability through sparse source competition and the allocation of answer-contingent credit to the **right space**. It does not justify hardcoding actor rules or source addresses, nor prove geometric representation capacity is insufficient.

## Independent audit, artifact integrity and limits

- One pinned original native release run exited successfully. Original receipt `s41/evidence/native-once.jsonl`: **467 JSONL records**, SHA-256 `b34cad6b1ffc50cd6a20abfebe85f60ff5747807d3198950dc57100a3eafacf4`. Stage tally: 1 input seal, 48 finite differences, 108 original full optimizer trials, 36 causal comparisons, 1 mechanism gate, 1 NTP gate, **16 native NTP steps, 256 native sparse serving replays**. No rerun or post-result tuning.
- Independent read-only `s41/analyze.py` independently checked frozen input SHA-256, all registered grid coordinates, finite-difference sign calculations, each direction/zero triplet's observed actual loss and group step statistics, median gradient-step sign, thresholds and exact gate decisions, all 16 native NTP steps and 256 replay receipts, 16 unique replay identities per checkpoint and source-key lag evidence. All checked successfully. It does **not** independently rederive full native butterfly backward calculus or integer AdamW internals.
- Independent summary `s41/evidence/INDEPENDENT-SUMMARY.json`: SHA-256 `1c9c7acb3c756194dea9b05c30e53f3cf61b76e2dd8cc0d19200405f934d6451`.
- Native-vector library **139/139** tests and S41 harness **4/4** tests passed before model run. The original production Rust and serving paths were untouched. No learned checkpoint persisted or promoted.
- External research context consistent with this audit, **not proof about R4**: Lu Xia, Stefano Massei and Michiel E. Hochstenbach, *On the convergence of the gradient descent method with stochastic fixed-point rounding errors under the Polyak–Łojasiewicz inequality* (2025), https://link.springer.com/article/10.1007/s10589-025-00656-1 ; Kaiyan Zhao et al., *Direct Quantized Training of Language Models with Stochastic Rounding* (ACML 2025), https://proceedings.mlr.press/v304/zhao26b.html . These papers analyze quantization/rounding under different assumptions; they do not establish that the R4 algorithm inherits their guarantees.

## Scientific decision and next non-semantic experiment

**S41 succeeded as a fundamental *local geometric update alignment* audit. S41 did not solve geometric language learning.** The original training objective's inability to assign answer-contingent WQ/WK source-selection gradients is an experimentally reproduced **bottleneck in credit transport** for these prompts, even when the same parameters can descend on general synthetic geometric objectives.

**Recommended S42 (not executed here):** preregister a **general support-aware prediction credit and gradient alignment study** using *only actual NTP loss*, no gold occurrence index or rule. For every visible causal memory candidate, compare native model's prediction-loss response under a small **general, label-agnostic score or key perturbation** with the off-support surrogate gradient's predicted direction, and measure whether this predicts actual decrease in original loss when moving the geometric parameters. This directly connects the S36/S37 surrogate's successful but semantically shortcut-prone source-election mechanism to S41's verified native geometric gradient and optimizer direction. Require off-support stability, finite geometric step tests, an independent inverse-label control, diverse actual token sequences and guarded generalization. No hard-coded actor/source behavior, no new transformer/softmax serving, no S21 sealed TEST. Any candidate must improve original next-token loss and *full source competition* under held-out exposed distributions before qualification; otherwise report negative results.
