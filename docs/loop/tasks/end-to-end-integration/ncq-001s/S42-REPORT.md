# NCQ-001S.42 | Original-loss causal sparse-support audit: top-eight crossing is not positive support; S36 surrogate not objective-aligned

**Disposition: COMPLETED pinned Mac-native research experiment, exact real-NTP-loss parity PASS, causal key-intervention coverage PASS, surrogate off-support objective-alignment gate FAIL, WQ/WK-only optimizer general learning gate FAIL.** No semantic source rules, actor binding code, source-address supervision, dense serving fallback, or trained checkpoint promotion. The result refines the fundamental geometric learning problem beyond the S35–S41 gradient/optimizer audits.

## Protocol, frozen inputs, and native implementation

S42 protocol committed *before S42 code* at `d0136921c`. Native executable and research-only core instrumentation committed *before its first model experiment* at `b5f149703`, on isolated worktree `ncq/001s42-support-objective-20261203`, based on canonical origin/main `babcd8d1e` (merged S41 plus contemporary Claude research). S39's unqualified conflicting branch was not imported. Full original frozen model SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; tokenizer `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`; checked by both original binary and read-only independent audit. Original reserved S21 TEST unopened. Model weights trained in-memory only and not saved.

Research-only `ButterflyV4Model::research_native_target_loss_probe` uses **the same original integer forward, original hierarchical 64+64 target scores, actual copy votes and `loss_and_grad_64`** as native NTP, while permitting the caller to perturb one ephemeral causal session KV key. It accepts only the current query input token and normal next target token; it accepts **no labeled source address**. Normal production `ButterflyV4Model::step`, `ButterflyV4Prepared`, original sparse top8/sparsemax, BPTT and default AdamW remain unchanged. S36 backward research-only evidence now records per-entry `read,copy,centered` loss-derived score credits without altering the original surrogate adjoint arithmetic. The instrumentation uses no actor parsing and no trained semantic rules.

**Integrity gate passed:** the new probe's *full coarse+fine loss* matched `accumulate_sequence_grad` **exactly on all 32** original historically exposed S25 prompt/target cases (16 prefixes × correct/exchanged next-token targets). No approximate or substituted loss was used for causal conclusions. All 1,032 candidate-label head0 cases were probed, including every visible causal occurrence, not a hand-selected gold source.

## Exact native key intervention experiment

For every originally visible head0 candidate, perturb its temporary original KV key only along the **largest-magnitude coordinate of the frozen query**, with the sign chosen to raise/lower its source score, independently of target identity. Re-execute original native query forward for a *local* integer key displacement of 8,192 and a *top8 boundary-seeking* displacement computed from the candidate's observed source score versus the frozen eighth-ranked score plus 512, capped at 1,048,576. For each candidate and label, record both signs, true native loss difference, actual top8 inclusion, positive sparsemax support and S36 read/copy/combined score-adjoint sign. Causal entries newly appended at the queried step were correctly perturbed in their **pending previous-key** representation, preserving original one-token key lag. The key interventions are **diagnostic only**, never a trainable oracle address and never applied to permanent model parameters.

Across the 16 correct-target exposed prefixes, **516 head0 candidate occurrences** were probed: **388 originally off top8**, **128 originally selected** (8 per prompt). The exchanged-target label control contained the same 516 candidates with identical frozen query directions.

| Correct-target, original native head0 | Number | Changed top8 membership under key step | Changed positive sparsemax support | Changed *actual native NTP loss* |
|---|---:|---:|---:|---:|
| Off top8, **local** intervention | 388 | 10 | **0** | **0** |
| Off top8, **boundary-seeking** intervention | 388 | **388** | **0** | **0** |
| Already top8, local intervention | 128 | 8 | 7 | 12 |
| Already top8, boundary-seeking intervention | 128 | 0 | **68** | **68** |

The exchanged-target controls likewise showed **388/388 off-top8 boundary selection crossings and 0/388 native-loss changes**. The change of top8 membership did not grant any of those newcomers **positive sparsemax mass**. Every originally excluded candidate remained *prediction-inert under these registered finite interventions*, even after entering the selected top8. This identifies **two separate barriers**: hard rank cutoff, followed by the more consequential positive-weight support of integer sparsemax and the resulting actual copy/read output. A query/key update can cross the first while having zero effect on NTP loss.

This result is **bounded**: the boundary key step was aimed at the *eighth-ranked score*, not the **positive sparsemax threshold of the active high-score subset**. It does not prove all larger interventions or all possible model states are flat. Many finite key perturbations also are off the manifold reachable by one native parameter update. It does show that simple off-top8 straight-through credit is *not automatically aligned* with actual native loss.

## S36 score-credit signs vs measured real NTP loss

The original S36 copy-only surrogate generates nonzero off-support counterfactual candidate score credit even when the native forward has no local or registered boundary score-loss response. Thus the exact registered primary **off-support copy-credit gate failed**: it required at least 10 candidate cases with nonzero native loss differences and at least 55% sign agreement, but there were **0 eligible nonzero cases**.

Among **already-selected** correct-target candidates whose *boundary* perturbations actually changed loss, native S36 score-credit sign agreement was:

| Research-only score-credit path | Agreement with sign of actual two-sided NTP loss change |
|---|---:|
| Read-only | 26 / 68 |
| Copy-only | **25 / 68** |
| Combined | 25 / 68 |

These are **finite-step response concordances**, not precise Jacobian accuracy tests. Large support changes can make even a correct local derivative disagree with a two-sided finite loss perturbation. Nevertheless, the low concordance and completely flat originally excluded candidates materially weaken the claim that the S36 surrogate provides an objective-aligned descent direction.

S36 credit remains **answer-label-sensitive**: across all 516 head0 candidate occurrences, original correct/exchanged target centered credits differed on **485** for copy-only and **516** for read-only/combined. Some directions reversed sign. That label sensitivity by itself does not imply an informative or loss-decreasing geometric signal.

## Separate genuine WQ/WK parameter-update study

The pre-registered native optimizer experiment updated **only WQ/WK gradient coordinates**, copying them from the original real NTP loss-derived S36 ablations (read-only, copy-only, combined), using two exposed article0 TRAIN prefixes with only final-answer-token supervision. Correct/exchanged next-token labels were independent inverse-target controls; each had actual descent and exact gradient-reversal branches. The 12 experimental arms and all-zero-gradient native AdamW control each ran **four true full model integer AdamW steps** (lr_q8=512, wd_shift20, eps16, sparse_skip=true, learn_pkm_keys=true, seed42), fresh moments and identical original frozen checkpoint. All non-WQ/WK training gradients were zero by construction, but unavoidable original weight decay/rounding on other parameter groups was preserved and matched by zero-gradient control.

**All 12 active WQ/WK arms had nonzero geometric gradients** (~20,352 WQ/WK coordinates), and all finished at *different true WQ/WK parameter hashes* from the zero-gradient control. That demonstrates real geometry movement, not a disabled optimizer. Yet after step4, the original **two TRAIN prompts' correct next-token loss was 4,443,242 in every branch**, including the zero-gradient control. The baseline frozen pair had loss 4,443,709; the small −467 improvement is explained by the matched original optimizer-only decay/rounding effect under this design, not by qualified answer-sensitive geometry learning.

Across the full 16 exposed original sparse replays, **all 13 arms were 0/16 correct full first-head source rank1, 0/16 positive original first-head sparsemax mass, and 0/16 greedy correct next-answer token** after step4; top8 membership remained 8/16 for every arm. None achieved even one strict reciprocal binding episode.

A useful original-NTP loss-direction negative control on the 8 historically exposed article1 (not TRAIN) prompts:

| WQ/WK-only optimizer arm after four native steps | Article1 correct-token loss sum | Difference from zero-gradient control |
|---|---:|---:|
| Zero-gradient original AdamW | **16,082,870** | 0 |
| Copy-only **correct-label descent** | **16,083,267** | **+397** (worse) |
| Copy-only correct-label **gradient reversal** | 16,082,515 | **−355** (better) |
| Combined correct-label descent | 16,083,267 | +397 |
| Read-only correct-label descent | 16,081,489 | −1,381 |
| Read-only correct-label reversal | 16,083,545 | +675 |

Read-only produces a small favorable article1 loss difference, but without any TRAIN improvement beyond zero control, or original sparse source/answer qualification. Copy-only's sign reverses the desired true-loss result. These are small integer differences relative to ~16 million loss units, so do not overinterpret a single four-step trajectory; the required **train + article1 + true source-election + reciprocal** gate failed for *all* modes.

**Research conclusion:** under the frozen model and registered sequences, native WQ/WK responds to surrogate gradients but the training objective remains unchanged relative to matched optimizer-only control. Straight-through credit flows across hard top8 and into WQ/WK, but is not shown to deliver a direction that improves original NTP loss or emergent contextual source selection. This does not establish that the geometric architecture is incapable of learning language. It does reject further unqualified scaling of the same off-support surrogate as a compelling solution.

## Independent reproducibility and audit

One pinned release native experiment exited **0** after ~223 seconds; it was not rerun or retuned. Original receipt: `s42/evidence/native-once.jsonl`, **1,646 rows**, SHA-256 `642c1c4fb0f27643f1658830b55aacdd508386b2dfb9f2283954d2bbdb97805a`. Stages: 1 frozen input seal, 32 exact loss-parity records, 96 original-loss surrogate gradient records, **1,032 all-candidate key interventions**, one intervention integrity gate, 52 actual optimizer steps across 13 arms, and 432 original serving/source+NTP-loss replays.

Independent read-only auditor `s42/analyze.py` passed, verifying input SHA256, exact parity for both target labels, all visible candidate coverage, all two-scale/±score perturbations and original source selection records, independent per-mode score credit consistency, loss-difference signs, 12+zero actual AdamW trajectories, frozen source key-lag diagnostics, correct native loss/source score metrics, and registered gate results. A separate cross-experiment regression comparison confirmed the *complete 20,352-coordinate combined WQ/WK gradient SHA-256* for the frozen original two TRAIN examples was byte-identical to pinned S37 step1 for **read-only correct, copy-only correct, combined correct, and combined exchanged**. This directly checks that S42 observational metadata did not change original surrogate gradient arithmetic. It does **not** independently reconstruct every internal native butterfly derivative, or mathematically prove any estimator unbiased.

Independent audited summary `s42/evidence/INDEPENDENT-SUMMARY.json`, SHA-256 `2e2bd78c7de947c97bf0d360aaaa3631e73358cd95ee1874d3aa89f7d61ceb5d`. Preflight native-vector suite **139/139** passed, S42 harness **4/4** passed. No canonical serving code or model checkpoint was replaced; research-only native loss-probe method and per-candidate S36 metadata were added under the existing butterfly research feature.

**Independent external mathematical context, not a claim that R4 inherits their guarantees:** André Martins and Ramón Astudillo, *From Softmax to Sparsemax* (ICML 2016), https://proceedings.mlr.press/v48/martins16.html, derives a Jacobian supported only on strictly positive sparsemax weights and describes the discontinuity at support changes. James Hooper and Alexander Shekhovtsov, *Generalized and Optimal Straight-Through Estimators* (AISTATS 2026), https://proceedings.mlr.press/v300/hooper26a.html, examines bias/variance conditions for estimators of discrete computations. These motivate further work on objective-consistent geometric learning; they neither validate R4's current surrogate nor prescribe a transformer/softmax fallback.

## Next fundamental research gate (S43, not implemented here)

**Find an objective-calibrated geometric method for crossing into *positive sparsemax support***, not just entering top8. Study a task-independent, antithetic, loss-based score/key perturbation estimator with query/source-symmetric sampling and fixed integer precision budgets, using only genuine original NTP loss and **no gold source address/actor/grammar labels**. Register the scale distribution before running on any exposed eval and measure actual positive-support activation, unbiasedness/bias, signed loss-direction performance, general semantic-free sequence tasks and eventual learning without presentation-order shortcuts. No model architecture fallback; no new semantic rules.

S42 clarifies why the current R4 research track is still genuinely geometric: the challenge is aligning **learned memory geometry, sparse active support and training credit** under original integer computation, not adding more hand-coded language behaviors.
