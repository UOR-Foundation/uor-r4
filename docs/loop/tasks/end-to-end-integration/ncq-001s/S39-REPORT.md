# NCQ-001S.39 | Fractional integer moments recover subthreshold credit but fail strict geometric fitting qualification

**Disposition: native experiment completed, independently audited, micro-gate PASS, geometric-fitting gate FAIL, genuine next-token phase correctly SKIPPED by registration.** This is an actual task-independent learning-mechanism study, not an actor/source-specific intervention. The research question was whether retaining fixed-point subthreshold gradient information can yield better native geometric fitting than the original AdamW. It has produced useful bounded mechanistic evidence, but did **not** qualify an optimizer replacement. Do not silently reinterpret a micro-gate pass as improvement in language understanding, or a small fitting deficit as general proof the optimizer is inferior.

## Protocol integrity

- Research order committed *before implementation* at `20700f421`; implementation and harness pinned *before first native checkpoint run* at `48facd2b9`.
- Isolated worktree `ncq/001s39-fractional-optimizer-20261203` from merged S37 canonical-main `d45a3a4b6`. S38's general operator audit was available separately on PR #4434. Other worktrees and canonical checkout preserved.
- Frozen original checkpoint `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`, tokenizer `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. SHA-256 verified before run by native harness and independent audit. Original S21 TEST never opened. All learned states ephemeral in RAM; no checkpoint promoted.
- Native algorithm is pure integer, no new forward operator, no new serving step, no softmax, dense runtime matmul, actor/grammar/source rule, or inference-time source oracle. The only new library API is **explicitly opt-in** `apply_adamw_step_fractional`, sharing the original full V4 update traversal, decay and stochastic rounding with legacy. Existing `apply_adamw_step` delegates to unchanged legacy recurrence.
- Original registered optimizer settings: eight full native AdamW steps per arm, `lr_q8=512,wd_shift=20,eps=16,seed=39,sparse_skip=true,learn_pkm_keys=true`. There was **one release-mode original S39 run**, exit code 0, 292 JSONL receipts. No post-result retuning or reruns.

## The two actual integer moment recurrences

Original legacy first moment and variance, from zero optimizer state:

```
m_next = trunc_toward_zero((7*m + g) / 8)
v_next = floor((63*v + g*g) / 64)
gradient_step_q8 = trunc((m_next * lr_q8) / (floor_sqrt(v_next) + eps))
```

S39 experimental scaled moments `M ≈ 8m`, `V ≈ 64v`:

```
M_next = trunc_toward_zero((7*M + 8*g) / 8)
V_next = floor((63*V + 64*g*g) / 64)
gradient_step_q8 = trunc((M_next * lr_q8) / (floor_sqrt(V_next) + 8*eps))
```

Both retain existing i16 persistent weights, clamp limits, original seed-indexed stochastic rounding to integer weight increments, same original weight decay, optimizer iteration, and original geometric serving. Fractional state has scaled meaning and **must never be interchanged** with an existing legacy moment state. `M` remains an i32 and `V` a u64 with saturation in the new path. This is an opt-in **research candidate**, not a mathematically proven unbiased high-precision Adam implementation.

A critical limitation: even the scaled first moment has residual truncation. For a constant gradient `g=+1`, `M_1=1` and `M_2=trunc((7+8)/8)=1`, an **absorbing low-resolution state**. It stores a nonzero unit signal, but still does not build the ideal continuous exponential moving average. Preserving a unit moment is therefore not sufficient to recover all long-term accumulation dynamics.

## Native microbenchmark: successfully recovering small-signal displacement

The fixed trial placed exactly one synthetic gradient on the original frozen model's WQ first butterfly shear coordinate, without any language examples. The new and old optimizers each received constant gradients of magnitude `[0,1,4,7,8,16,64,256]` and both signs, for eight steps. An independent full-model zero-gradient AdamW arm isolated rounding/decay-only parameter movement.

| Magnitude, constant gradient | Legacy g+ after eight steps vs zero | Fractional g+ | Legacy g− | Fractional g− |
|---|---:|---:|---:|---:|
| 0 | 0 | 0 | 0 | 0 |
| 1 | 0 | 0 | 0 | 0 |
| 4 | 0 | **−7** | 0 | 0 |
| 7 | 0 | **−8** | 0 | 0 |
| 8 | −8 | −8 | 0 | 0 |
| 16 | −8 | −8 | 0 | +1 |
| 64 | −16 | −17 | +10 | +10 |
| 256 | −24 | −24 | +18 | +18 |

The micro-gate **PASSED** exactly as preregistered: fractional first moments for magnitude1 were nonzero (±1, with variance1), at magnitude4 the positive-gradient arm moved the actual WQ parameter relative to the zero-gradient control, and magnitude≥64 did not move opposite the expected sign. Native code and the independent validator both confirmed every moment recurrence across all micro arms and eight steps.

But this is **not** symmetric small-gradient learning: a negative gradient of magnitude4 did not move the same coordinate under the fixed original update seed. All observations are from one registered seed; stochastic rounding and remaining integer precision could cause directional bias or path dependence. No broad unbiasedness claim is supported.

## General geometric fitting: strict gate failed

Second registered task contains **no tokens, actors, or linguistic labels**. It trained the original model's native WQ `ButterflyLinear` projection toward a different seeded native `ButterflyLinear` teacher on **16 fixed synthetic geometric vectors** (half amplitude1024, half amplitude16384). Actual native student forward and butterfly backward produced squared-error gradients; those were applied through the full original V4 model optimizer with persistent per-arm moments. Eight steps, fresh identical checkpoint per optimizer arm. Teacher and input vectors were fixed before run, no special semantic objective.

| Geometric fitting squared error (sum, 16 samples) | Result |
|---|---:|
| All three arms initial | 1,442,114,655,170 |
| Legacy AdamW after step8 | **1,432,254,389,902** |
| Fractional moments after step8 | 1,432,258,962,148 |
| Zero-gradient original AdamW after step8 | 1,442,118,593,694 |

Both active optimizers improved on frozen initialization by about **0.68%**, while zero-gradient drift slightly worsened fitting. Yet the fractional variant ended **4,572,246 squared-error units above the legacy variant**, about **0.000319% of final loss**. This is a very small but real registered disadvantage in this one deterministic fitting trial. It is neither evidence of universal inferiority nor authority to retune the experiment after observing the result.

The registered fitting gate required `fractional_final < zero_final` **and** `fractional_final <= legacy_final`. It passed the first condition but **failed the second**. Consequently, the exact next-token experiment (original native answer-only NTP, same existing S25 exposed prompts, zero source oracle) was **not executed**. That is an expected protocol behavior, not an incomplete runtime or silent omission.

## Independent audit and native verification

- Immutable original S39 receipt `s39/evidence/native-once.jsonl`: **292 rows**, SHA-256 `1ecebee7b9fcb6ae5caedbc097cac6e8009eac18aadb30f1f65f02a27912c6dd`. Stage counts: input1, micro-zero8, micro256, micro-gate1, fitting24, fit-gate1, NTP gate1; **no NTP or NTP replay receipts**.
- Independent read-only `s39/analyze.py` verified fixed model/tokenizer SHA-256, registration values, all 256 optimizer micro records, every integer first/second moment recurrence, zero-gradient reference, both geometric fit score tracks and gate decisions, and absence of NTP when preregistered gate failed. Audited summary `s39/evidence/INDEPENDENT-SUMMARY.json`: SHA-256 `3b21687c70ba64bcbb718e184d874033a5f3dd8dbfbd8425d4f426b60b98a5fe`.
- Native-vector library **138/138** tests passed, including two new low-level opt-in/zero-gradient control tests. S39 executable harness **2/2** tests passed. CI and protected merge must pass before canonical main integration.
- Independent audit **did not** rederive native BPTT or prove loss derivative correctness; the mathematical recurrence and source instrumentation are directly inspected, and genuine native learning is executed in the original harness.

## Scientific outcome and next fundamental question

**What was learned:** R4's original integer optimizer really has an absorbing low-gradient moment state, and a simple scaled-moment integer extension can partially recover signal, including one actual i16 butterfly weight move at gradient4 without a source-address label. However, the same extension only approximates first-moment accumulation, remains sensitive to the discrete per-step weight rounding, and did not beat existing AdamW on a preregistered general geometric fitting study. No claim of a solved learning architecture, better NTP, semantics or generalization is warranted.

**Recommended S40, not performed here:** Design a **general, sign-balanced, error-feedback precision-preserving integer optimizer** with carried fractional remainders in moments *and* weight deltas (or an unbiased stochastic rule with verified seed variation). Separate optimizer arithmetic error, gradient normalization and actual parameter update resolution; preregister independent multi-seed symmetric tests with no actor rules. Require proof/measurement of zero-gradient invariance, consistently signed small-gradient changes and better-than-original loss reduction on multiple task-independent geometries before enabling it in ordinary NTP. Only promote experimentally qualified changes. Never hard-code semantics or compromise original sparse geometric serving.
