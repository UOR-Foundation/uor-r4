# NCQ-001S.38 | General geometric learning dynamics: native inverse, adjoint directions, and optimizer precision

**Disposition: completed, task-independent, preregistered native audit.** This is an audit of general-purpose geometric learning mechanisms, not an actor-binding workaround. It changes **zero production source files**, introduces **zero linguistic rules**, never opens reserved S21 TEST, never modifies the original checkpoint, and makes **no claim** of emergent language competence or superior performance versus transformers.

## Reproducible method and provenance

The authorized Mac executed this study from canonical-main base `82b3c6865`, in isolated worktree `ncq/001s38-geometric-learning-audit-20261203`. Research registration: commit `4f9396109`. Native audit harness and dependency lock pinned **before the original model experiment** at `afdb75ca2`. Original frozen UORBFY04 SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; tokenizer `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`.

One completed pinned native release run returned **453 JSONL records**: one input seal; **108 reversible LiftingButterfly**, **108 two-butterfly-diagonal ButterflyLinear**, and **108 RMSNorm** synthetic cases; **128 native optimizer receipts** for 8 gradient magnitudes × 2 signs × 8 steps. For operators, the fixed grid was dimensions 8/64/256, 12 deterministic seeds, amplitudes 1,024/16,384/131,072, and four input and parameter directions per case; central integer perturbations ±256 in input coordinates and ±64 in i16 butterfly shear parameters. This is not a sampling of real user text or masked source labels. Synthetic probes use native operators and native backwards, with no float arithmetic in native implementation or experiment harness.

The original independent read-only audit `s38/analyze.py` checked grid completeness, raw source-input hashes, every integer finite-difference sign and relative-error calculation, genuine optimizer moment recurrences (recomputed separately), explicit zero-gradient reference trajectories, all 16 optimizer arms, native checkpoint integrity and sealed TEST. It does not independently implement whole native forward/backward, prove exact differentiability, or benchmark real downstream language. The original receipt was not re-run or tuned. Native-vector library preflight **136/136** and S38 harness **2/2** tests passed.

## Mathematical map of the actual native representation spaces

| Native component | Actual represented space and computation | Learning implication |
|---|---|---|
| Reversible lifting butterfly | Persistent `i16` shear coordinates in Q15, sequential dyadic three-shear integer lifting (approximately an orthogonal continuous rotation, **exactly invertible as an integer map** in tested nonsaturated cases) | Shear coordinate space is **not automatically** the manifold `SO(D)`; fixed-point rounding and potential wrapping break exact continuous isometry |
| Structured `ButterflyLinear` | Two learnable lift networks surrounding a learned diagonal Q12 scale | Even in an ideal real-valued relaxation, unrestricted diagonal scales allow non-isometric stretching, conditioning and singular-value collapse |
| Rotor and recurrent transport | Unit quaternion constructed from a 3D tangent chart on `S³`, Q15 quaternion products and stereographic gates; hidden and recurrent state in bounded integer activation coordinates | Quaternion unit constraints and chart clamping are relevant locally, but hidden vectors and all other parameters do **not** inherit one universal Riemannian metric |
| RMSNorm | Integer Q15 normalized feature vectors with Q12 coordinate gains; integer `isqrt`, reciprocal and clamping | Approximately radial-scale invariant and often tangent to a sphere-like normalization direction, but quantized and not globally invertible |
| Sparse PKM and KV read | Learned product keys with discrete sparse top4 selection, and causal KV top8 by score followed by integer sparsemax support | Source-support changes are **discontinuous**; exact ordinary derivative cannot pass through an excluded discrete occurrence. Existing S36 competition credit is a training-only straight-through surrogate, not an exact derivative |
| Full native optimizer | Per-i16-parameter Euclidean-coordinate Adam-like moments (β₁=7/8, β₂=63/64), truncation, fixed-point stochastic rounding, optional anchor decay and clipping | Not a metric-aware or explicitly manifold-retracted optimizer; importantly, integer moment truncation creates a **true zero-credit basin** for sufficiently small raw gradients |

The continuous chain-rule backpropagation conventions used in native butterfly code are approximations to a continuous relaxation of rounded integer forward maps. The phrase *exact integer adjoint* in source comments is therefore stronger than warranted mathematically. For an integer-quantized map, classical derivatives either do not exist at jumps or vanish on constant plateaus. Central finite differences measure approximate descent direction on a chosen **finite step size**, not a derivative identity.

## Direct measurements of geometric operator quality

| Task-independent native test | Observed evidence |
|---|---:|
| Lifting butterfly exact inverse recovery | **108/108** |
| Lifting butterfly exact input reconstructed during backward | **108/108** |
| Lifting input gradient sign vs central finite difference | **432/432** |
| Lifting shear gradient sign vs central finite difference | **417/428** nonzero both |
| Full butterfly-diagonal-butterfly input gradient sign | **431/432** |
| Full butterfly-diagonal-butterfly input-shear gradient sign | **402/432** |
| RMSNorm input gradient sign | **429/431** nonzero both |
| Median lifting squared-norm deviation | **18 ppm** (0.0018%) |
| Worst sampled lifting squared-norm deviation | **2,014 ppm** (0.2014%) |
| Median RMSNorm radial-adjoint dot relative to absolute terms | **68 ppm** |
| Median integer difference in RMSNorm output after doubling input | **L1 = 2** |

**Directional fidelity is strongly amplitude-dependent, especially for learned parameter gradients.** For raw LiftingButterfly shear probes, signs matched **133/141** nonzero comparisons at amplitude 1,024, **140/143** at amplitude 16,384, and **144/144** at amplitude 131,072. For the composed `ButterflyLinear` input-shear probes, signs matched **118/144** at amplitude 1,024, **140/144** at 16,384, and **144/144** at 131,072. Median relative shear-probe mismatch for the composed operator fell from **548,084 ppm** at amplitude 1,024 to **11,289.5 ppm** at amplitude 131,072.

This is evidence of **quantization/conditioning sensitivity**, not proof of faulty symbolic calculus. Finite increments can cross rounding jumps; sparse support, activation clipping and small true derivatives can change signs even when the formal relaxed derivative is correct. In fact, high-amplitude probes agree much better on the fixed registration, consistent with signal falling below resolution at small amplitudes. The reversible blocks seem structurally healthy; the composed gradients exhibit more noise at low signal-to-quantization ratio.

## Native optimizer sensitivity: clear task-independent defect in learning resolution

The optimizer audit used actual `ButterflyV4Model::apply_adamw_step`, with frozen initialized WQ butterfly shear `9144`, a synthetic gradient on **one WQ shear only**, full original model AdamW, eight steps, and a separately run zero-gradient weight-decay reference for that exact coordinate. No checkpoint was saved. Magnitudes were registered as `[0,1,4,16,64,256,4096,1048576]`, each with positive/negative signs.

| Constant single-coordinate raw gradient | Step-8 WQ change vs zero-gradient control, positive | Negative |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | **0** | **0** |
| 4 | **0** | **0** |
| 16 | -8 | **0** |
| 64 | -17 | +9 |
| 256 | -25 | +17 |
| 4,096 | -29 | +21 |
| 1,048,576 | -29 | +22 |

The independent integer moment audit reproduced **every** first and second moment. The culprit in the low-gradient regime is explicit: native AdamW calculates `m_new = trunc_toward_zero((7*m_old + g)/8)` and `v_new = floor((63*v_old + g²)/64)`. From zero moments, for a *constant coordinate gradient with |g|≤7*, `m` remains identically zero forever. For |g|≤7, `v` also stays zero. Therefore the gradient-driven `grad_step` is identically zero; any weight changes are due to decay or stochastic rounding of decay alone. This is not merely eight slow steps: in this exact scenario **the numerical optimizer cannot integrate the small gradient at all**. It affects general credit assignment independently of whether a token is grammatical or meaningful.

One registered 16-gradient negative arm likewise made no net parameter movement at eight steps, while positive 16 moved -8. Such finite-sample asymmetry is affected by signed update rounding and deterministic stochastic keys. It is not itself evidence of systematic bias without a separate larger-seed study.

Large gradients eventually produce comparable step magnitudes (4096 and 1048576 saturate near the per-step normalization/update range), another reason nonzero gradient counts and raw scales do not describe effective learning dynamics.

**Limits:** This does not establish that every real S35–S37 gradient is below the moment threshold or that this issue alone explains actor-specific learning failure. Those experiments had many large nonzero WQ/WK gradients; the S37 copy arm crossed the sparse election barrier. Instead, it establishes a **general-purpose low-signal information loss** that warrants targeted architecture-level correction.

## Research judgment and priority

1. **Proven low-gradient credit extinction:** fixed-point moment update destroys constant sub-8 raw per-coordinate gradient signals with zero initial moments. Address with a *general*, mathematically controlled fractional-moment accumulator, stochastic unbiased moment accumulation, or another consistent precision-preserving integer optimizer, not a linguistic rule.
2. **Quantization-conditioned backward directions:** compounded butterfly gradients at small activations have 118/144 directional agreement in this finite-grid test, versus 144/144 at high amplitude. An honest optimization design must measure update-space sensitivity, gradient precision budgets, scaling and sign reliability across training-relevant activation distributions before increasing model depth.
3. **Geometry is heterogeneous:** integer lattice shear coordinates, quaternion `S³` elements, Q12 diagonal scales, hidden normalization directions and discontinuous sparse support are *different* geometrical objects. A global Riemannian optimizer is not justified without local metrics and demonstrated advantage. The first useful repair should preserve existing non-transformer sparse forward and quantized serving while fixing optimizer credit preservation.
4. **Separate representation from election:** S37's 8/16 shortcut establishes source support movement but zero reciprocal semantic correctness. A future NTP learning experiment should assess generalization only **after** a task-independent native backward/optimizer audit meets its own quality gates.

**Recommended S39 (not implemented here):** Pre-register and compare a loss-preserving integer fractional-moment optimizer against the existing integer AdamW on (a) task-independent synthetic geometric projection optimization first, (b) ordinary next-token prediction on exposed and later reserved prospective splits only by approved qualification policy. Require identical native forward and model parameter formats, unbiased/stable update proofs where applicable, exact zero-gradient and sign controls, per-component actual weight displacement, and better learning curves **without** a source-address, actor grammar, word-specific gate, or transformer fallback.

## Evidence and reproducibility

- Research order: `S38-ORDER.md` at `4f9396109`; frozen native executable `s38/src/main.rs` at `afdb75ca2` before source checkpoint execution.
- Native one-run receipt: `s38/evidence/native-once.jsonl`, **453 rows**, SHA-256 `bf8c3d3ceca9a32b1aae5528ff7ed298257f50997a8f77b47930c854ce33e1db`.
- Independent checked summary: `s38/evidence/INDEPENDENT-SUMMARY.json`, SHA-256 `4002e164e5be9246e58a311f8f56ad8244c457a47c58f562c562ae028088ff76`.
- No production Rust files touched, no semantic-specific model rules, no optimizer replacement installed, no checkpoint promotion, no S21 TEST exposure, and no asserted advancement to frontier capabilities.
