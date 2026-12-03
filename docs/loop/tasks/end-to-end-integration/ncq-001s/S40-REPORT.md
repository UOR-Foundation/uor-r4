# NCQ-001S.40 | Signed integer error-feedback repairs update symmetry but does not outperform native geometric learning

**Disposition: COMPLETED single pinned native task-independent optimizer study; formal micro-gate PASS, multi-geometry fitting gate FAIL, original next-token training SKIPPED.** No semantic workaround, no source-address supervision, no new language-specific routing, no serving change, and no checkpoint promotion. S40's evidence adds meaningful numerical insight while explicitly **not** qualifying the candidate to replace R4's default optimizer.

## Executed evidence and protected baseline

- S40 protocol committed *before implementation* at `80f142ac8`, on isolated worktree `ncq/001s40-integer-error-feedback-20261203` from canonical merged-S38 `de6735ad1`. S39's pending opt-in fractional-moment experiment was **not** used as the base or promoted.
- Full S40 research-only implementation and compiled native test harness pinned before original experiment at `6d3f0d6a9`; the original Mac release experiment ran **once**, exited 0, and produced **2,916 JSONL receipts** in 73.57 seconds including compile/execution.
- Frozen checkpoint SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` and original tokenizer SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`, verified before native run and independently at audit. The reserved S21 TEST remained unopened. All trained states existed only in RAM.
- The original V4 AdamW kernel was preserved **byte-identical**, code-only SHA-256 `eaa616206731010857067dfa2c78a282dc06ae77232fa40e70d0d57ab81ac232`. The default full optimizer now delegates to the original kernel through an opt-in dispatcher; a dedicated unit test checks default dispatch against the original kernel for the same signed synthetic update series. No model serving/sparse top8 or checkpoint encoding code was modified.
- New API `ButterflyV4Model::apply_adamw_step_error_feedback` takes a dedicated, external `V4ErrorFeedbackState`. It never affects default model training or inference unless explicitly called. The candidate uses a separate Q8 first-moment array, Q8 second-moment array, signed Q8 weight-step residual and unchanged i16 native weights, full original parameter-slice traversal, weight decay categories and clamps. A fresh optimizer state is required.

## General integer learning equations

For each clipped raw gradient `g`, let signed `M` carry 256 times the ordinary first moment, unsigned `V` carry 256 times ordinary second moment, and signed `R` carry sub-integer Q8 weight-step remainder:

```text
M' = trunc_toward_zero((7*M + 256*g) / 8)
V' = floor((63*V + 256*g*g) / 64)

D_Q8 = clamp(
    trunc_toward_zero((M' * learning_rate_Q8) /
        (16*isqrt(V') + 256*epsilon)),
    -4*learning_rate_Q8, +4*learning_rate_Q8
)
A_Q8 = D_Q8 + original_native_weight_decay_Q8 + R
delta_weight_integer = trunc_toward_zero(A_Q8 / 256)
R' = A_Q8 - 256*delta_weight_integer
weight' = native_i16_clamp(weight - delta_weight_integer)
```

If the final i16 clamp discards a requested step, the residual is cleared instead of accumulating impossible movement. All arithmetic is integer, with widened accumulators and saturation for moment overflow; no dense forward matrix product, float runtime, softmax or transformer components. The algorithm uses deterministic signed truncation for the output step, rather than the legacy per-coordinate stochastic `splitmix64` rounding; that design choice has real implications for seed diversity.

This is **not** proven unbiased stochastic optimization or a metric-aware Riemannian update. Its purpose here is to test whether preserving numerical credit to the eventual i16 parameter can improve general learning without special semantic rules.

## Fixed four-seed, paired-sign 32-step native micro-study

Real, frozen full V4 optimizer was stepped 32 times per arm/magnitude/sign/seed using a synthetic gradient solely at original KV WQ first butterfly shear coordinate. Arms: original `legacy` and opt-in `feedback`, each with separate full-model zero-gradient baseline. Magnitudes `[0,1,4,16,256]`; signs ±; seed values `[40,41,42,43]`; lr_q8 512, weight-decay shift20, epsilon16, sparse_skip=true, learn_pkm_keys=true. The only injected coordinate was an **optimizer mechanism test**, not an oracle or language training signal.

| Raw constant gradient | Legacy displacement vs zero, typical observed range | Feedback displacement vs zero (same for each of 4 seed labels) |
|---|---:|---:|
| g = 0 | 0 | 0 |
| g = +1 / −1 | 0 / 0 | **−3 / +2** |
| g = +4 / −4 | 0 / 0 | **−11 / +10** |
| g = +16 / −16 | seed-dependent: −4 to −32 / 0 to +32 | **−34 / +33** |
| g = +256 / −256 | seed-dependent: −90 to −113 / +82 to +104 | **−96 / +95** |

The candidate now preserves and moves **both signs of a unit gradient**, and residual-symmetric paired updates differ by at most one integer weight unit in these scenarios. The original optimizer has actual signed/seed-dependent quantization variation at small gradients. The pre-registered formal micro-gate passed: zero-gradient reference parity, signed gradient4 movement, and balanced signed 4/16/256 updates each registered as **4/4 seed labels**.

**Important qualification discovered by independent audit:** the deterministic error-feedback candidate **does not use its supplied stochastic seed**. Consequently **all four candidate micro trajectories are identical** and constitute **one distinct deterministic trajectory**, not four independent stochastic replications. The four reported seed labels do not prove variability robustness for this candidate. The independent summary explicitly records `distinct_feedback_micro_trajectories_across_four_seeds = 1` and `four_feedback_seeds_are_independent_stochastic_trials = false`. Formal protocol output says PASS, but it must not be marketed as multi-seed evidence of unbiasedness. Fix this study-design defect in the next experiment instead of concealing it.

## Four independent geometric targets: actual fitting gate FAIL

The next registered gate used native `ButterflyLinear::forward/backward` to fit the original frozen model's WQ butterfly projection to **four different seeded native butterfly teachers**, using exactly 16 deterministic task-independent feature vectors (alternating amplitude 1,024/16,384), eight full native optimizer steps per arm/teacher. This experiment has no BPE tokens, actor identities, source addresses, linguistic labels or semantic targets. Other gradients were zero but the full original optimizer weight-decay traversal remained active.

| Teacher seed | Original AdamW final squared error | Error-feedback final squared error | Zero-gradient final squared error |
|---|---:|---:|---:|
| 40 | **1,436,187,064,687** | 1,436,519,525,183 | 1,446,125,570,503 |
| 41 | **1,416,804,795,299** | 1,417,156,015,306 | 1,426,751,782,997 |
| 42 | **1,419,441,518,051** | 1,419,826,957,061 | 1,429,463,320,711 |
| 43 | **1,418,545,304,343** | 1,418,869,717,193 | 1,428,399,321,143 |
| **Total** | **5,690,978,682,380** | 5,692,372,214,743 | 5,730,739,995,354 |

The new optimizer produced a real improvement over decay-only fitting on **all four teacher geometries**. However, it finished **worse than default AdamW on all four**. The aggregate excess error is **1,393,532,363 squared-error units**, roughly 0.0245% above legacy's total final loss. This gap is much smaller than the total improvement against zero, but it is consistent in sign across all four different teachers and fails the preregistered superiority gate.

The fitting gate required feedback better than zero on all four teachers, noninferior to original AdamW on at least three, and noninferior in aggregate. Only the zero-gradient comparison passed. **Gate FAIL**; no original NTP phase was run. An optimizer can produce beautifully balanced small-gradient steps and still lose on general fitting under a fixed learning-rate and step schedule.

## Evidence, validation and scientific limits

- Original native receipt `s40/evidence/native-once.jsonl`: **2,916 rows**, SHA-256 `b04a557cca20e97ea1bc6eb5c7351c8d5f0e9116d841796d99b40b01db6e62ad`. Exact counts: inputs1, 256 full-model zero-gradient step receipts, 2,560 micro-gradient step receipts, micro-gate1, 96 fitting-step receipts, fit-gate1, NTP-gate1; **zero** NTP or NTP replay receipts. No reruns or adaptive parameter selection.
- Independent read-only audit `s40/analyze.py` passed: verified original checkpoint/tokenizer hashes, all registered seed/gradient/step combinations, rederived **all feedback M/V and Q8 residual weight-step recurrences and resulting i16 weight changes**, separately validated zero-gradient reference trajectory and gate calculations, checked four fitting teacher/arm/step grids and recorded lack of NTP. This is substantially stronger than simply checking optimizer hashes; it does not independently rederive the native butterfly backward calculus.
- Independent summary `s40/evidence/INDEPENDENT-SUMMARY.json` SHA-256 `def1825d842b2a070db6e066fb38face3312696f5e51e4400e76833e8108e98f`.
- One post-run read-only audit assumption was corrected: the harness reports `None` (shown as zero) for *last nonzero-gradient coordinate* when gradient is exactly zero, even though weight decay legitimately accumulates a private fractional residual. The auditor now derives and checks the zero-gradient decay residual separately. **The pinned native implementation and original 2,916-row receipt were never changed or rerun.**
- Native-vector library tests **139/139** passed, including signed-symmetry, zero-gradient and byte-compatible legacy-dispatch controls; S40 harness **2/2** passed. No production candidate promotion, no S21 TEST exposure, and no claims about semantically emergent behavior.

## Consequence and next research direction

**Established:** integer error feedback can close the signed low-gradient parameter-displacement gap that remained after S39, without altering R4's sparse geometric serving. **Not established:** that the candidate improves general geometry learning, that multi-seed stochastic robustness is achieved, or that small-gradient rescue solves the separate sparse prediction-credit and semantic representation problems.

**Recommended S41, not performed in S40:** shift to **geometric update calibration and objective-aligned credit**, rather than blindly scaling gradient precision again. Before language experiments, preregister directional derivative versus *actual one-step native loss reduction* across butterfly shears, diagonal scales, recurrent transports, normalization and parameter groups. Control for effective update norm and learning rate; compare parameter-space updates in physically meaningful geometric coordinates and account for quantized plateaus. Include genuinely distinct initial weights and teacher geometries, not four seed labels fed into a seed-independent candidate. Repair arithmetic/conditioning only if it improves **task-independent** fitting and stability; preserve learned/emergent semantics, no hand-coded relationship rules or transformer fallback.
