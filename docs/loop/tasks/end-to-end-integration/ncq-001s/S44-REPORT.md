# NCQ-001S.44 | Shared WQ/WK prediction-loss sensitivity is real, but sampled gradient does not qualify

**Disposition: COMPLETED pinned native Mac experiment; shared-parameter loss-sensitivity gate PASS (8/8), read-only shared-gradient sign gate FAIL (3/8), direct correct-label descent gate FAIL, native AdamW objective-descent gate FAIL, held-out and reciprocal gates FAIL.** S44 moved from S43's *temporary causal memory-key interventions* to genuine trainable shared WQ/WK butterfly parameters, using **only original next-token loss and ordinary next-token targets**. No gold source address, actor-specific mapping or semantic rule was injected into optimization. This is a bounded result, not a claim that R4 cannot learn geometrically.

## Protected baseline, protocol and execution

- Original S44 protocol committed **before implementation** at `c41bb67c5` in isolated `ncq/001s44-shared-parameter-20261203` worktree, based on S43 PR #4441 research branch while protected merge was pending. Native Rust harness and dependency lock committed **before the frozen-model experiment** at `64b51118f`. No production native-model source files were modified in S44. If S43 merges, S44 may be rebased **without modifying or rerunning the executable or original receipt**; the original registration and executable commit IDs remain historical provenance.
- Frozen UORBFY04 checkpoint SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; tokenizer `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Original S21 TEST sealed. Checkpoint original remained hash-identical, and every candidate and training update was held only in memory.
- Original pure-integer native butterfly WQ/WK, original NTP `accumulate_sequence_grad`, unchanged original integer AdamW and original sparse top8/sparsemax serving used. **139/139 native-vector** and **3/3 S44 harness** tests passed before native run. The executable was run **once** in release mode on the authorized Mac, exited successfully, and produced **363 immutable JSONL evidence receipts**.
- Original receipt `s44/evidence/native-once.jsonl` SHA-256 `8122c4af4b6adb1423d5b042b16aff1e05732c3e3bed0d71b80f0ecaf690c0d9`. Independent audited summary `s44/evidence/INDEPENDENT-SUMMARY.json` SHA-256 `91dbf9d602262c7744f7fe7d36f7f7d860c036d0d882eb3d9a767f2a88d21f09`.

## Core mathematical test: parameter-space, not memory-entry-space

S43 proved an excluded memory candidate can receive positive sparsemax mass when its *temporary cached key* receives a sufficiently large intervention. That does not mean a shared WQ/WK weight update can cause the same effect.

S44 sampled **eight fixed label-blind Rademacher directions** `u_j` across every coordinate of shared trainable WQ/WK butterfly *input shears, Q12 diagonals and output shears*. Directions were deterministic `splitmix64(seed XOR ordinal)`, with seeds 44–51. Each original frozen checkpoint was evaluated at `θ + εu_j` and `θ − εu_j`, with fixed amplitude ε ∈ {512,4096} and masks `WQ-only, WK-only, joint`, totaling **48 paired directions × 2 next-token label assignments = 96 direction-pair receipts**. Every direction and amplitude was registered before any observations. Only original NTP loss from the two historically exposed article0 TRAIN prompts determined the scalar objective response. Eight historically exposed article1 prompts were held outside training; four ordinary text final-token examples were independently held out. The existing 16-prompt source-location annotations were used *only for replay evaluation*, never the update or perturbation selection.

A true finite response is `ΔL_j = L_NTP(θ+εu_j) − L_NTP(θ−εu_j)`. It is a **two-sided secant across a quantized, discontinuous sparse-support system**, not a classical derivative. The experiment compared the sign of this true loss response to `g_S36 · u_j` for each native S36 `read_only`, `copy_only`, `combined` loss-derived surrogate gradient, with exchanged-target controls. The native model computed all scores and losses; no external dense model approximated them.

**All eight registered joint WQ/WK ε=4096 correct-target directions had nonzero original TRAIN loss differences: 8/8**, qualifying the pre-registered shared-parameter probe gate (minimum 4/8). Consequently, genuine original next-token loss **does respond to finite changes of the actual trainable geometric parameter space**, not only to temporary KV memory edits. Several lower ε=512 probes remained flat; this confirms nonuniform quantized response, and does not imply smooth differentiability.

### Comparing native surrogate gradients to actual parameter-space loss response

| Native pre-existing WQ/WK gradient surrogate | Correct-target sign concordance, eight joint high-budget directions |
|---|---:|
| Read-only | **3/8 (37.5%)** |
| Copy-only | **5/8 (62.5%)** |
| Combined | **5/8 (62.5%)** |

The originally registered read-only shared-direction threshold of 60% **failed**, although its *memory-key-space* S43 concordance had been 226/381 = 59.3%. Conversely copy-only was weak in S43 (198/381), but aligned in 5/8 of the fixed S44 **shared-parameter** directions. This apparent reversal is **not evidence of improvement**: different perturbation spaces, different geometric scales and only eight parameter directions preclude a statistically defensible claim. The correct local memory-score sensitivity does not automatically map through the shared WQ/WK butterfly pullback to a reliable parameter-update gradient.

The deliberately exchanged-token control changed the high-budget direction signs in 2/8 coordinates: correct `[+,-,-,+,+,+,-,+]`, exchanged `[+,-,-,+,+,+,+,-]`. This demonstrates ordinary next-token target dependence, but not a semantic relationship or a qualified parameter estimator.

## General antithetic loss-based shared-parameter candidate

Without any source-address labels or actor indices, construct a task-independent, 8-direction loss-based estimator for **every shared WQ/WK coordinate**:

```text
u[j,i] = ±1 from splitmix64(seed[j] XOR (index[i] + 1) * fixed_u64_constant)
s[j]   = sign(original_NTP_loss(theta + 4096*u[j])
              - original_NTP_loss(theta - 4096*u[j]))
G[i]   = 256 * SUM_j (s[j] * u[j,i])
```

Compute separate correct- and exchanged-label `G` vectors using the same frozen directions and their own next-token losses. This is a **heuristic antithetic score-function direction**, **not** an unbiased estimator of an exact derivative of the integer system. The independent Python auditor reproduced each seeded signed direction and independently verified the complete i64 estimator hashes: correct `e2b1b175e97d07dcedcf8191e48ff6b957b84a171a7f9e35dcfded3a5d6d851a`, exchanged `3f19191a3fe647d906d37b1592ba9eebeb47cf464aeae33b107b36494cdb533c`. Correct-target `G` had **16,396 nonzero shared WQ/WK parameter coordinates**. Estimation never used gold *source* positions, even though the evaluation fixture carries those for reporting.

## Actual original-loss results: finite step and native optimizer

A fixed **single direct shared-parameter step** `theta ± 512*sign(G)` applied to every WQ/WK i16 coordinate, with exactly the same original forward and original checkpoint, provided a finite causal direction control.

| Direct finite shared-parameter arm | Correct two-prompt TRAIN original NTP loss | Article1 held-out original NTP loss | Ordinary-text held-out original NTP loss |
|---|---:|---:|---:|
| Unchanged frozen original | **4,443,709** | 16,082,160 | 5,223,954 |
| Correct-target estimator **descent** | **4,443,709** | 16,080,734 | 5,223,808 |
| Correct-target estimator reversal | **4,443,709** | 16,081,749 | 5,221,705 |
| Exchanged-target estimator descent | 4,442,743 | 16,071,313 | 5,222,059 |
| Exchanged-target estimator reversal | 4,443,709 | 16,083,217 | 5,223,764 |

The correct-target estimator failed its preregistered direct-step gate because the *training loss remained flat*, equal to both its reversal and the frozen original. The exchanged-label estimator had a different and more favorable train-loss response in this trial; it is not evidence of semantic generalization and illustrates how source-free, label-derived perturbations can still point in unintended directions.

The genuine optimizer experiment subsequently ran **eight original native full AdamW steps** with the fixed corresponding sampled `G` coordinate array, lr_q8=2048, wd_shift=20, eps16, seed44, from identical model weights and fresh moment states. All non-WQ/WK gradient coordinates were zero; full native weight decay still ran in every arm, including the matched zero-gradient control. Correct/exchanged estimator descent and gradient-reversal controls were evaluated independently. The estimator was **not** recalculated after each update, and no output was used to tune the candidate.

| Eight native AdamW steps | Original correct TRAIN NTP loss | Article1 NTP loss | Four ordinary held-out text loss |
|---|---:|---:|---:|
| Zero-gradient native AdamW | **4,439,752** | **16,089,838** | **5,222,715** |
| Correct estimator descent | **4,439,752** | 16,089,683 | 5,223,027 |
| Correct estimator reversal | **4,439,752** | 16,089,892 | 5,222,418 |
| Exchanged estimator descent | **4,439,752** | 16,088,901 | 5,222,381 |
| Exchanged estimator reversal | **4,439,752** | 16,090,473 | 5,222,660 |

All five actual native optimizer arms had **identical** correct two-prompt NTP loss, including zero-gradient control. The apparent improvement versus frozen 4,443,709 is therefore fully explainable by common optimizer-only decay/rounding; it does **not** qualify learning from sampled geometric credit. The correct descent variant mildly improved article1 relative to zero (−155 loss units) but worsened held-out ordinary text (+312), so even the held-out nondegradation gate failed. Opposite arm hashes confirm WQ/WK geometry was genuinely different, not a disabled training update.

The full original sparse serving replay of 16 exposed prompts at step8 (and original frozen/finite direct-step comparisons) remained **0/16 full first-head rank1 source choices, 0/16 positive head0 sparsemax mass and 0/16 correct greedy next-answer tokens** across every evaluated optimizer arm. No strict reciprocal binding episode was acquired. The registered improvement/generality gate therefore failed.

## Research interpretation and limits

**Positive, established in actual native parameter space:** the frozen original prediction objective can respond to shared WQ/WK geometric changes at a fixed large integer scale, and those responses are label-dependent without hand-coded source-address supervision. This is an actual empirical bridge from temporary key-space support effects (S43) to model-parameter-space objective sensitivity.

**Negative, decisive for this candidate:** eight antithetic directions, large finite perturbations and an arithmetic sign estimator did **not** produce a direct correct-target descent or an effective eight-step native AdamW loss improvement against matched controls, and did not generalize to reciprocal original source election. S36 gradient directional correspondence is inconsistent between temporary-memory and shared-parameter spaces.

**Do not infer:** that R4 is incapable of learning, that SPSA can never work, that geometry cannot represent context, or that training-language behavior requires manually coded semantics. The eight direction samples are too few for an unbiasedness proof; high-dimensional integer perturbations can cause large state distribution and sparse support shifts, while small optimizer steps can remain on objective plateaus. These constraints require more principled, lower-dimensional geometry parameterization, objective-aligned stochastic finite differences and separation of *representation, memory support and reachable trainable update scale*.

## Independent verification and next research gate

One pinned original native release experiment exited 0, produced exactly **363 JSONL records**: frozen input seal1; S36 gradient receipts6; 96 paired WQ/WK finite parameter directions; 32 fixed joint high-budget replay receipts; probe gate1; training gate1; estimator2; four direct finite-step arms; 64 direct finite-step replays; frozen baseline replay16; 40 actual optimizer steps; 20 checkpoint/held-out loss receipts; and 80 step8 optimizer replays. No S21 TEST access, no checkpoint writes or production native source changes.

Independent read-only `s44/analyze.py` verified fixed original input hashes, **all 48 paired directions × two labels**, original loss differences, gradient alignment count, probe threshold, all estimator signs, complete independently computed seeded integer Rademacher vectors and estimator SHA-256, 4 direct parameter arms and full replay coverage, optimizer/held-out control comparisons, and all qualification gates. It **does not** rederive native full NTP BPTT arithmetic independently; the original loss was computed by the existing native model.

**Recommended S45 (not performed here):** a task-independent **reachable-update geometry study**, pre-registering lower-dimensional butterfly parameter directions and the **actual finite native score/positive-sparsemax support changes produced by *real optimizer-sized* updates**. Distinguish score-gradient alignment in the local tangent approximation from finite integer plateau crossing, and identify coordinate groups/scales where a shared update changes original NTP loss without massive high-dimensional random perturbations. Use original NTP only; no semantic oracle, source-address rules or transformer fallback. Require independent real-loss descent and held-out nondegradation before advancing.
