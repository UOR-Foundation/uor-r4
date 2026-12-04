# AR-009 REPORT | Original integer quaternion frame law holds; learned native reader/writer projections do not commute

**Disposition: completed ORIGINAL NATIVE Mac CPU geometry/architecture diagnostic, algebraic exact Q8 property PASS, original learned WQ/WK exact-frame commutation FAIL, independently audited. No new trained model, correct source-binding result, production code change or milestone promotion.**

## Negative findings first

1. **The frozen learned projections violate the proposed quaternion frame-equivariance property.** Applying a known exact Q8 basis rotation to the original normalized KV input *before* frozen learned WQ/WK does **not** reproduce the result of applying the same rotation to the final original Q/K head0 outputs. This projection commutator is nonzero for **24/24 WQ** reader queries and **48/48 WK** source-key predecessor inputs. WQ median 64-coordinate discrepancy norm is **300,588.248** Q15 integer coordinate units; WK median **298,441.761**. Maximum absolute single-coordinate discrepancy is **129,845 WQ** and **111,988 WK**. The original WQ/WK are unconstrained learned structured butterfly projections, so non-equivariance is **not an implementation defect** unless the model architecture explicitly promises the law.
2. **Unmatched independent frames corrupt native scores.** For exact independent `gq=i`, `gk=j`, scoring original frozen 64D query and key without relative-frame correction changes **48/48** native integer `kv_score` results and flips the original two-source head0 preference in **11/24** full queries. This is a deliberately wrong-frame negative control, **not** a source accuracy improvement. Correct relative transport restores all scores and preserves the original, often wrong, selection.
3. **The algebra does not solve relational binding or lexical output.** The exact common-frame theorem and per-key relative transport require meaningful intrinsic query and key states and inferred frames. The original model does not have an identified contextual frame variable, and the real source-order perturbations of earlier NCQ experiments are not proven to be quaternion-frame changes. AR-009 did not train or modify any hidden state, copy cursor, source election or greedy next-token output. It did not test the historical strict-gradient-heldout actor population or reserved S.21 TEST.
4. **Arbitrary tangent rotations have finite Q15 error.** Exact mathematical S³ dot invariance does not imply exact fixed-point score invariance for tangent-unit quaternions. On this original sample, the common tangent native `kv_score` was identical for **29/48** query/key pairs, deviated by at most **1 integer score unit**, and every deviation was within its independently recomputed **sample-specific analytic bound** (largest bound = 10 units). No activation clipping occurred. Two different approximate-frame transports remain unqualified and need a separate error proof.

## What passed: original algebra on frozen native vectors

On 24 historical previously exposed S.59 TRAIN original actor questions, across crossed value assignment and both original fact orders, the pure native original Q15 and `kv_score` functions were exercised on **48 actual frozen writer-key/query pairs**:

| Frozen original operator challenge | Result |
|---|---:|
| Exact score equality for all 8 Q8 common-frame transforms × 48 real pairs | **384/384 PASS** |
| Exact Q8 relative transport with different known query/writer frames | **48/48 PASS** |
| Negative control, independent frames *without* transport cause score changes | 48/48 |
| Two-source original preference flips in negative control | 11/24 |
| Approximate S³ tangent common-frame error within calculated bound | **48/48 PASS** |
| Original WQ commutation with known exact Q8 input transform | **0/24** |
| Original WK commutation with known exact Q8 input transform | **0/48** |

The signed 8-element quaternion subgroup acts as an exact orthogonal signed permutation on original Q15 vectors. Native `quat_mul_q15` does not round these products because every signed term is an exact multiple of `2^15`. The original native `kv_score` receives the same integer dot sum. With distinct frames `gq,gk`, original key-view transport `gq⊗conj(gk)` restores comparison in the reader frame. All 64 Q8 frame pairs were also tested for closure/composition and transport in a separate native unit test. See `LAW.md` for full law, fixed-point derivation and qualifying limits.

## Direct original V4 projection challenge

For real frozen native normalized KV inputs `n` from the original model and the exact quaternion `i`, the harness directly runs the original learned `kv.wq.forward(L_i n_q)` and `kv.wk.forward(L_i n_k)`. It compares their first 64 outputs against `L_i kv.wq.forward(n_q)[:64]` and `L_i kv.wk.forward(n_k)[:64]`. These are tests on *real original native WQ/WK* with original learned parameters, not a constructed synthetic projection.

All expected original readout keys and queries are cross-checked with actual runtime `fast.kv_last` and physical `kv_mem.entry_step` provenance. In one preregistered full original prompt, the reference `ButterflyV4Model::step` and optimized prepared `step_greedy` were checked for **every token**: greedy, coarse/fine hidden, full recurrent carry and physical memory were bit-identical. A read-only archived baseline comparison to the original AR-005 historical TRAIN24 `frozen` panel matched all **24** actor-query snapshots, their 48 source scores, keys, token answers and original writer positions.

A relative-frame fix placed *after* unconstrained learned projection can preserve a score if it is provided the correct frames, but it does not make the original projection intrinsically equivariant or learn a useful actor→value relationship. The observed large commutators are an architectural design constraint for any future implementation. Distinguish this from claims that the frozen V4 code is mathematically incorrect as currently specified.

## Input integrity and experimental scope

- Research branch `ncq/ar009-observer-frame-law-20261204` stacked after AR-008 `66d429353` PR #4468 and S59/AR002..AR007 predecessor chain; canonical `main` and original production crates untouched by this research unit.
- Frozen UORBFY04 checkpoint SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; original matching ByteBPE tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Exact native model byte roundtrip verified before interpretation. Original artifacts kept on Wick.
- Only original historical **TRAIN articles0,2,3** and 24 question prefixes: three articles × two value swaps × two fact orders × two query actors. Historical strict gradient-heldout articles1,4,5 and extra6 were **not accessed**. Reserved sealed S.21 TEST not accessed.
- Original native integer geometry, scoring, source pointers and coarse/fine output were not modified or overridden. Artificial Q8 transforms are used **offline after the actual writer/query**, or in offline alternative learned-projection calls on transformed frozen normalized input. They do not route or choose any source based on gold target. No optimizer, training step, checkpoint serialization or serving PR changes occurred.

## Quantitative finite precision

Exact group Q8 is not the same as arbitrary continuous S³. Under the known native `unit_quat_from_tangent_q15(5000,-11000,9000)`, the 48 original key/query Q15 scores have:

| Quantity | Measured |
|---|---:|
| Exactly preserved native score | 29/48 |
| Maximum score difference | 1 |
| Maximum sample-specific certified error bound | 10 |
| Saturated transformed coordinates | 0 |

The bound (derived in `LAW.md`) accounts for departure from exactly unit Q15 quaternion plus ≤0.5 integer rounding per Hamilton output coordinate; it must **not** be generalized to clipping or arbitrary independently estimated frames. Every test input and output was below the original `ACT_CLAMP` threshold.

## Reproducibility and independent audit

- One original Apple silicon Mac native execution, exit0, **74 JSONL records** with one input seal, 24 original frozen model-row readouts, 48 gauge pair score tests and one aggregate summary. Original artifact `ar009/evidence/native-once.jsonl` SHA256 `ceb35efe267cb812b537f8a8a3d3f2ce579c68aa6d83445bdb3c5ea497cf1eb1`.
- Independent saved-evidence Rust auditor, which **does not open model or tokenizer**: verifies 48 original integer `kv_score` outputs, exact 384 Q8 shared gauge checks, 48 asymmetric relative-frame restorations, 48 negative-control changes, 48 sample-specific tangent error certifications, 24 frozen AR005 original readout matches and WQ/WK commutator differences from stored original projected outputs. Audit verdict **PASS**, SHA256 `592483bfb899dd573802396aafba5d0c7257ceeea30240bf92c153e9671b17fe`. This separate audit verifies stored outputs but **cannot independently reconstruct the learned WQ/WK weights without loading the checkpoint**; that provenance is asserted by the original native harness.
- One preregistered original frozen case (article0, unswapped, normal fact order, actor0) was rerun after code formatting; original seal, Q/K vectors, both original score comparisons and commutator outputs matched the archived first run **byte-identically**, SHA256 `7deb25b453eb36a2c9ed9c899d6f172dfa8a2d68fa1219ff5a276c854fec086c`. No expensive full replay is needed for an algebraic identity tested in the separate saved-only verifier.
- Pure native Rust mathematical regression tests: 2/2 PASS (full 8×8 Q8 table and tangent-error/negative control); native library existing 139/139 and no-research-feature production compile to be checked and preserved in this research unit.
- No new blind output improvement, GPU qualification, strict actor leakage, write to main, source-address gradient or changed serving code. This is a necessary mathematical and representation test, not an integration qualification.

## Decision and proposed next research unit

**Positive:** We have a nontrivial exact, low-cost quaternion transport law and a finite-precision error certificate on real original KV vectors. **Negative:** Original V4 learned projections do not satisfy naive quaternion-frame equivariance, and correct frames cannot be supplied from the ground-truth source address in production. Accordingly, applying an algebraic transport gadget to existing keys would just change coordinates, not teach the missing relationship.

**AR-010 (not executed here):** Develop a constrained actor-agnostic *frame-estimation and relation-binding operator specification* with a clear write-time frame state and read-time relative transport, a gauge-invariant objective induced by **real next-token prediction only**, compositional Q8 law and approximate continuous S³ error controls. Independently challenge representational identifiability, memory/runtime cost, gold-label leakage and backward credit path. Only after that review build a research-only prototype and require fresh identity/native reciprocal source, genuine next-BPE/greedy, ordinary4/16 nondegradation and CPU/GPU/WASM parity. Do not resume local WQ/WK optimizer-dose sweeps without a passed geometric binding design gate.
