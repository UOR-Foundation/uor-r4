# AR-027: Native geometric Q/K transport implemented, trainable, but relational binding fails

**Disposition:** Implemented and executed on Wick with genuine original ButterflyV4 next-BPE supervision, exact reference/prepared serving parity, 161/161 core tests passing, and independent saved-only audit PASS. Original actor–relation–object binding qualification FAIL. No original checkpoint, production release, or S21 TEST changed. No model promoted.

## Source custody and chronology

- Exact plan and gates were sealed before code or experiment in commit 972f3bed483621bdaccb40e1f000aaddb91c3f34 from clean origin/main f933fa1a93819f93ac1288d8fac4746e249e2d5b.
- Working native transport, original next-BPE training harness, and research-only integration committed BEFORE frozen original model execution in 2af7be436ac447fd053ae2e2434cd75da856718a. All 161 core native tests passed, including exact identity, real nonzero-angle reference/prepared equality, causal physical writer-key lag, original checkpoint roundtrip, 64D near-inverse tests.
- Frozen original UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e, ByteBPE tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Both independently verified before and after original native experiment. No sealed S21 access.
- One genuine original native optimized-release experiment exit0, **310 immutable JSONL records** SHA256 80695435943a5fc71a143cb5dc4eea3e69bdeeaf972033b5fdc2f212a15db186. Original 24 TRAIN examples, 24 STRICT examples per arm, two original BPTT epochs per trained arm, five frozen evaluation arms, full original reference/prepared replay and original masked hierarchical loss check on every strict/ordinary BPE. Research worktree isolated from unrelated edits in shared research checkout; no large formatting churn retained.

## Built mechanism: actual native geometry and BPTT

The new research-only native integer geometric module, butterfly_relation_transport.rs, preserves all 64 original Q/K coordinates. It implements 32 Q15 Cayley-plane rotations via integer rational coefficient construction, i64 multiply/accumulate, signed rounding and saturation. Reader Q64 rotates by +angle, physical committed writer K64 by -angle. Rotation happens INSIDE the existing native kv_forward, before ORIGINAL sparsemax/top8/causal copy scoring. Original reference ButterflyV4Model.step and optimized ButterflyV4Prepared.step_greedy share the same actual path, so this is NOT an offline score proxy. The same prior physical K64 persists across both actor queries. No future key or gold source address enters this operation.

Default None and explicit angle zero preserve original inference exactly, including greedy/hidden/carry/physical memory. The original UORBFY04 from_bytes loads no research transport; old to_bytes stays identical with transport disabled. An attempt to serialize ENABLED unversioned research angles deliberately fails rather than silently dropping them. This is not a deployable new checkpoint/artifact format.

The original accumulate_sequence_grad masked hierarchical NEXT-BPE objective backpropagates actual read/copy score adjoints through native transported Q/K, back to the original raw WQ/WK projectors and into the 32 angle parameters. Native rotation angle gradients use a finite-difference bounded straight-through approximation of the quantized geometry; do not claim exact smooth Jacobians for integer rounding/top-k. Four original next-BPE finite-difference sign comparisons agreed with the recorded angular surrogate (4/4), not proof of universal gradient correctness.

Native research angular update applies a fixed signed step of 256 to nonzero angle gradients, clamped +/-8192. Two epochs on historical S49 actor/object TRAIN articles 0,2,3 (24 true original ByteBPE examples), with an identical intentionally wrong-next-BPE control. No physical source labels or positions are used for learning. In correct-target training, 12/24 cases delivered angular gradient in epoch0, 14/24 in epoch1; all 32 angles changed both epochs. Actual original summed masked train NTP at epoch0: 49,505,138; epoch1 after first update: 49,054,976. Wrong target train sums: 50,109,309 and 49,775,318. No model checkpoint was saved.

## Strict heldout original native generation and physically fixed source tests

Gradient-heldout historical actor articles 1,4,5 provide 24 original native next-BPE queries and 12 COMPLETE reciprocal same-passage actor pairs. These identities have been studied previously elsewhere, so this is NOT a population-blind language evaluation. Two physical object writer keys are held identical while the final query actor changes. Gold object identities are used ONLY in offline grading. All BPE outputs come from ACTUAL original native greedy generation; original hierarchical loss is checked against true original masked BPTT. Four unrelated original ordinary final-BPE controls were evaluated per arm.

| Original real native arm | STRICT correct BPE /24 | Complete reciprocal physical sources /12 | STRICT original masked NTP | Ordinary4 original NTP |
| --- | ---: | ---: | ---: | ---: |
| Frozen baseline | 0 | 0 | 50,590,742 | 5,223,954 |
| Enabled zero-angle identity | 0 | 0 | 50,590,742 | 5,223,954 |
| Deterministic fixed nonzero angles +/-512 | 0 | 0 | 50,547,313 | 5,223,779 |
| REAL original next-BPE-trained angles | **0** | **0** | **50,250,814** | 5,224,408 |
| WRONG next-BPE-trained angles | 0 | 0 | 50,566,167 | 5,224,329 |

The correctly trained native geometry improves strict next-token loss by **339,928 original integer units (0.672%)** vs frozen baseline and by 315,353 vs WRONG target. Yet **zero real BPEs correct, zero second-presented fact answers, zero reciprocal physical sources, zero generated reciprocal episodes**. Original unrelated ordinary4 worsens by **454** compared with baseline. The preregistered semantic/ordinary-preservation gate FAILS. This is actual learning-in-the-native-forward, but still NOT useful source election or language.

## Independent audit

Separate Python audit rehashes checkpoint/tokenizer and immutable earlier AR024c original fixture receipt SHA256 11629229ca4e92d427fdbb270042f3652f2cf2455dd0e780eceb7bd72d2c08b2, independently matches original 24 TRAIN/STRICT target BPE/prefixes, recomputes all four 32-angle gradient group sums and signed integer angular updates from **96 genuine original BPTT gradient records**, verifies four finite-difference signs, all **120 original Q64/K64 integer physical source-score comparisons**, all **60 same-key reciprocal source pairs**, all **20 ordinary last-BPE original losses**, identity and full training and strict acceptance gates. Independent saved-only audit PASS, SHA256 **9d40b9a140f1018a83a51da25848ef395b1aa07f927d77fca51e2a03ae0044be**. It does not independently reimplement full ButterflyV4 forward/BPTT or original AdamW, which was not used for angular updates; original native executable independently asserted all reference/prepared equalities.

## Architectural limitation and next decision

The global 32-angle rotation is an actual learned full64 geometric score transformation, not a learned actor/relation/attribute binding memory. Ignoring rounding, opposite global rotations reduce to the bilinear metric q-transpose R(-2 theta) k; they cannot by themselves create new causal binding structure beyond the original learned Q/K content. The negative result argues against promoting this globally shared metric. The next substantive candidate is CONTEXT-CONDITIONED, locally invertible integer transport whose angles respond to causal actor/predicate state at each writer and query, with original next-BPE gradient reaching conditioning weights. Keep original physical writer-lag, wrong-label/matched-global controls, and strict actual generated reciprocal-answer and ordinary loss gates. No transformer, softmax, runtime dense matmul or source-address oracle fallback is authorized. Do not promote this failed experimental candidate.
