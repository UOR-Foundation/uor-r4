# AR-012 adversarial review | Native causal Q8 selector, source-election/output decoupling

**Review class:** Authoring-session, evidence-backed internal critique of the pinned current research branch, not a fresh-context external exact-head review. The independent saved-only Rust verifier is arithmetically independent, but does not independently rerun the original decoder. The PR remains DRAFT pending code checks and a separate exact-head challenge; no merge, GPU, release or model promotion.

| Gate | Determination and falsifier |
|---|---|
| C1 Frozen original model and tokenizer integrity | **PASS:** original UORBFY04 and ByteBPE fixed hashes; V4 original model remains byte-identical after research; frozen Wick files preserved |
| C2 Real native training signal | **PASS, bounded historical TRAIN only:** source immutable AR011 real 24×8 coarse/fine next-token losses. 288 independently rederived seed/epoch/frame-credit steps. The correct next BPE appears *only* through candidate loss during training and never in `Prototype::route`. |
| C3 Allowed geometric function | **PASS, research prototype only:** 8 four-coordinate native signed integer quaternion-lane local routing scores, deterministic tie, no D×D/V×D matmul, no softmax or transcendental. No new default production code path. This does **not** certify a full structural covariant relation learner. |
| C4 Causal inference inputs | **PASS, current code and saved rows:** frame chosen only from original Q64→4D lane fold obtained without any target. No actor ID/name, physical source address, expected answer, or source-rank branch in `selector.rs` and chosen-frame inference. |
| C5 Source-order / positional baselines | **FAIL transfer qualification:** strict learned seed5 8/24 correct actor-source, seed13 13/24; fixed identity/frame2 12/24. Learned strict native loss fails to beat simple fixed frame2 on either seed. |
| C6 True generated next token | **FAIL:** strict learned 0/24, extra learned 0/8, including second-physical-source correct next BPE 0/12. The actual greedy is computed using target-free `research_native_frame_greedy`, not inferred from logits or a labeled source. |
| C7 Reciprocal binding | **FAIL:** strict seeds 1/12 correct reciprocal source episodes (vs frozen 0), extra seeds 2/4; no generated correct next BPE. A one-episode score effect cannot close the language-output milestone. |
| C8 Ordinary language | **MIXED / BOTH-SEED FAIL:** seed5 ordinary4/16 worsens; seed13 ordinary4/16 improves, but both seeds must preserve as a prerequisite, and neither meets generated relational output. |
| C9 Control and leakage | **PASS with finite limitation:** shuffled-credit and no-update controls, fixed0 and fixed2 controls, initial weights deterministic per seed; train article0/2/3 only; strict1/4/5 and extra6 not accessed during any selector update. Historical strict identities have appeared in earlier research, so not fresh-blind. |
| C10 Original native parity / source provenance | **PASS within instrument:** original reference/optimized per-token carry, KV and coarse/fine parity, one-token writer key lag, original 64D source-key checksum-preserving Q8 read and exact integer recomputation. Learned selector does not modify the frozen key/value or output head. |
| C11 Evidence and compute | **PASS development scope:** Mac CPU original run, 344 JSONL rows, source receipts, independent 288 credit update and 384 native source score checks, two seeds, exact single-row replay. No GPU qualification, 200 fresh identities or new phrasing. |
| C12 Independent full adversarial review and integration | **OPEN:** requires separate review of integer prototype update sufficiency, representational limits, on-device throughput and source/copy/output credit path; no model release claims. |

## Key objections

A four-coordinate fold of the original Q64 may erase actor-query distinctions even if a 64-dimensional actor contrast existed, and the original WQ/WK projection did not satisfy the naive Q8 equivariance law (AR-009). The selector's local integer update is real prediction-derived learning, but **cannot create information absent from its causal features**. This can yield a fixed-frame or first-source shortcut; the no-update seed5 degenerates to frame2 for all 24 original TRAIN examples, and learned seed13 uses different frames on the unseen set without producing correct words.

The training source used AR011 candidate loss receipts from the same historical TRAIN24. These are legal genuine native next-BPE training-credit evaluations, but the historical posthoc loss oracle may not be imported at inference, and the independent reviewer must verify that no target is used by `route`, the feature fold or greedy method. A lower target-loss sum is not a correct word or a correct source.

Native source-election metrics expose a deeper mismatch: extra4 reciprocal pairs improve to 2/4 on one previously exposed identity, **while 0/8 generated next-BPE answers are right**. This indicates the causal coupling between geometric reader selection, multi-head copy, copy gates, coarse/fine head and emitted token needs the next instrument. It is not enough to add more frame prototypes or run more epochs.

## Authorized research continuation

**AR-013 should be an original frozen/native all-head copy-to-lexical-output attribution experiment, not another AR-012 training sweep.** Trace full per-head top-eight entries, sparse weights, copy gate, cursor fallback, coarse/fine copied-token votes, raw-versus-copied hierarchical logits, admissible greedy selection and actual emitted BPE under fixed original and one preregistered frame. No gold source routing or direct target supervision of a copy slot. Identify an integer operator that genuinely suppresses the source-to-token pathway under the original model and a lawful falsifier. Do not change model weights or merge this PR into canonical main without review. Explicitly preserve every negative and S21 TEST seal.
