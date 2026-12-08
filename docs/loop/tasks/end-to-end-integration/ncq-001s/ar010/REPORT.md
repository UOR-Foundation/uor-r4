# AR-010 REPORT | Relative Q8 frame law passes; semantic frame inference and next-token learning remain blocked

**Disposition: original native integer DESIGN GATE COMPLETE and independent saved-receipt audit PASS. Algebraic transport succeeds, but coherent frame transport preserves the frozen model's incorrect source decisions. No inferred frame estimator, trainable model, original next-token improvement, codec change or production serving operator was implemented or promoted.** This closes a bounded specification unit, not the project’s relational reasoning capability gap.

## Negatives first

1. **Perfect frame transport does not repair the wrong actor/source relationship.** Correctly transporting each authentic Q64/K64 pair from independently specified Q8 frames gives exactly its original frozen native `kv_score`, regardless of whether the original score favors the correct actor's source. The 12 original TRAIN questions requiring the physically second source remain wrong in all **12 × 64 = 768** coherent-frame instances. Across the 24 historical TRAIN questions, the physical first source still wins **23/24**. This is a necessary negative control: an isometry preserving already-wrong rankings cannot create learned identity binding.
2. **A frame label not tied to actual geometry corrupts the score.** Under an intentionally mismatched writer Q8 descriptor, **3,072/3,072** candidate source/frame comparisons changed their frozen original score. A descriptor cannot be attached to existing V4 keys by arbitrary lookup or an actor-specific shortcut.
3. **Absolute frame identity is unobservable through the scalar score alone.** **24,576/24,576** simultaneous common-gauge transforms of Q, K and their descriptors preserve the score exactly. There is a global gauge degree of freedom; finding the correct *relation* does not follow from choosing a canonical absolute orientation.
4. **A native learnable frame mechanism is absent.** The current frozen `ButterflyV4Model` has WQ/WK gradients but no frame descriptor parameter or adjoint through an eight-way hard Q8 `argmax`. AR-010 did not demonstrate a legal next-token-only frame-selection update, a causal input sufficiency theorem, or a correct answer emitted by a modified reader.
5. **Exact Q8 is a subgroup, not general contextual equivalence.** Reordered source facts and rephrased questions are not proven to transform by a single known quaternion group action; the frozen WQ and WK are non-equivariant under artificial exact Q8 rotations in AR-009. This mathematical contract is a candidate *constraint*, not an explanation of every original source-error mechanism.

## Experiment performed, original source and boundary

AR-010 starts from the original AR-009 immutable 74-record frozen native evidence: **24 previously exposed S.59 TRAIN** article0,2,3 prompts with two fact orders, two swapped value assignments and both queried actors, providing 48 real original head0 source query/key pairs. Input SHA256 `ceb35efe267cb812b537f8a8a3d3f2ce579c68aa6d83445bdb3c5ea497cf1eb1`, binding the frozen UORBFY04 checkpoint SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` and tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. **No original model or tokenizer was reopened**, no gradient or new checkpoint produced, and reserved S.21 TEST plus historical strict-gradient-heldout articles1,4,5/extra6 remain unopened.

The Rust research harness imports the project's original `quat_mul_q15`, `quat_conj_q15`, `kv_score`, `Q15_ONE`, `ACT_CLAMP`, `KV_TOP_K=8` and `KV_MAX_HEADS=4`. For every authentic pair, it enumerates all `f_q,f_k∈Q8` and checks

$$
 S\left(L_{f_q}q_0,\; L_{f_q\otimes\overline{f_k}}L_{f_k}k_0\right)
 = S(q_0,k_0).
$$

It also tests all common left gauges `h∈Q8`, where the correct relative transform conjugates as `h(f_q\bar f_k)\bar h`. This noncommutative check is stronger than the original AR-009 fixed i/j example. Deliberately wrong writer labels, omitted relative transport, and query-only absolute-frame correction are independent negative controls. All computations use native **integer** 4D quaternion operations and the original head0 KV scorer; no dense matmul, softmax or floating runtime math.

## Native finite results

| Property measured on original frozen TRAIN data | Observed |
|---|---:|
| Authentic original queries | 24 |
| Authentic original source scores | 48 |
| Exact relative-frame pairing, all 8×8 Q8 frames per source | **3,072/3,072 PASS** |
| Common global-gauge transformations, all 8 possibilities per pairing | **24,576/24,576 PASS** |
| Intentionally incoherent writer descriptor changes original score | **3,072/3,072** |
| No transport between independent original frames changes score | 2,688/3,072 |
| Incorrect absolute-only frame correction changes score | 2,688/3,072 |
| Frozen physical-first preference preserved | **23/24** |
| Frozen physically second correct source decisions | **0/12** |
| Coherent transported *wrong-second-source* score comparisons preserved | **768** |
| Frozen actor-conditioned correct next-token improvements | **NOT RUN** |

These measurements are an exact group-law demonstration, not a trained semantic model or an original changed scoring path. They also show the difference between nonzero native coordinate/score movement and actual causal semantic retrieval.

## Constrained design specification and runtime budget

The proposed model-memory extension is `(key64, value/provenance, frame_q8)` at **writer time**, with a separate inferred `frame_q8` for each reader query. Each of up to four original heads maintains its own descriptor, aligned with one-token delayed `prev_key` and full `KvMemory.keys_x` provenance. The source scorer must apply `f_q⊗conj(f_k)` to **every eligible source key** before original top-eight selection, sparsemax and advancing copy; the query cannot select a descriptor using its correct source address.

The uncompressed research representation costs **1 descriptor byte per source per head** (3 bits information) versus the original 64×i32 = **256 key bytes/head/source**: an incremental 0.390625% of head0 key bytes, not including original memory values, metadata, allocator overhead or codec packing. Transport requires **16 Q8 four-coordinate signed permutations per source per head**. The ranking path remains O(N×64×H) for N visible entries and H heads; `KV_TOP_K=8` limits picks **after** source scoring, not the complete scan. No measured throughput, codec compatibility, GPU/WASM parity, or trainable Q8 selector exists in this unit.

The proposed causal descriptor `f(h)` uses only writer/query hidden state available at each step, with no future BPE/answer actor oracle. However, **it is not implemented**, and the original exact Q8 `argmax` has no ordinary gradient away from ties. Before implementation, a bounded native finite-candidate next-BPE-only loss-difference rule or a separately certified integer continuous rotor adjoint must be specified, with real original copy/cursor feedback. See `SPEC.md` for representation, gauge identifiability and loss reachability constraints.

## Verification and review status

- Original AR-010 integer design harness exit0 with **26 JSONL records** (seal + 24 real frozen TRAIN cases + aggregate), SHA256 `ed42eddd8d9d34eeb48f776a3beba903eec752d67c83aeaf09074f61531fc63a`.
- Independently authored and compiled separate Rust saved-evidence auditor loads only AR-009 original JSONL plus AR-010 receipts, no original model or tokenizer, and independently reproduces **48 original integer `kv_score`**, **3,072 all-frame exact comparisons**, **24,576 common-gauge comparisons**, erroneous descriptor and no-relative-transport controls, and the 768 preserved incorrect second-source instances. Verdict **PASS**, original audit SHA256 `6dab0e247ce0434e7e9a7589dccd1580efb989b82b268992c6a0bcb241631f43`.
- Two Rust pure geometry/identifiability tests PASS; byte-identical native post-format replay PASS. Existing native source/serving crates are unchanged by this PR. The prior AR-009 original checkpoint/serving parity and 139 library tests are retained as context, and a separate current native library test/no-research-feature build receipt is required for this close.
- `REVIEW.md` contains **eleven explicit PASS/FAIL/NOT_IMPLEMENTED gates** with an internal authoring-session adversarial critique. It is **not an independent fresh-context PR review** and cannot replace the required exact-head reviewer.
- No source-address supervision, pretrained lookup router, checkpoint modification, production operator/codec change, GPU training, blind model milestone, strict-gradient-heldout access or sealed S.21 TEST access.

## Decision and next bounded unit

**Pass only the algebra and complexity contract into further research. Do not promote the frame-inference mechanism.** The key unresolved problem is acquiring an actor-conditioned relation representation and an observable, source-address-free next-token learning signal for a causal relative-frame estimator, while preserving the native writer-key lag and copy output.

**AR-011 (proposal only):** A bounded, research-only **frame-credit reachability/refusal test** on original TRAIN histories. Before any optimizer step, vary all eight actor-agnostic Q8 frame candidates at the genuine writer and query boundaries, score **the actual original next-BPE loss** through the full memory/sparsemax/copy/greedy path with all source rivals, and test whether a legal integer finite-difference credit signal exists without looking up the correct source key. Add a null/gauge/shuffled-frame control, and refuse cases where the same observable causal state would require contradictory outputs. If original prediction credit cannot distinguish frames or the compute bound is unacceptable, stop and synthesize alternative relational geometry rather than launching another parameter-dose sweep. No fresh blind transfer or trained model promotion until lawful gradient path and genuine reciprocal generated answer pass.
