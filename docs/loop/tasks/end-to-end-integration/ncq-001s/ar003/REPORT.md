# AR-003 REPORT | Native geometric operator transport at the frozen final query

**Disposition: completed operator-local diagnostic, integrity PASS, relational selection FAIL, causal attribution INCONCLUSIVE.** This is genuine CPU-native reference/fast matched-model execution on the owner's Mac, not an unexecuted proposal. No serving behavior, learned model, trained checkpoint, tokenizer, sealed S.21 TEST, or original S.59/AR-002 evidence changed.

## Negatives first

- All **24/24** actual native queries still select the first physical source over the second, **0/12** reciprocal source episodes, and **0/12** correct greedy next-BPE outputs for first-source and **0/12** for second-source questions.
- Although query-dependent contrast is oriented toward the right actor-specific source in **9/12** pairs (and median |D/B| from AR-002 is only 3.288%), no change to WQ/WK, sparsemax, copying or language ability was achieved.
- The operator trace identifies **systematic Euclidean actor-contrast attenuation at gated mixture**, not a causal explanation of failed source election. The gate and new key/value binding mix context-dependent vectors. The paired contrasts at the same timestep can have different geometric rotations and different gate values. Ratios are descriptive, not fixed-rotation isometry proofs, gate ablations, or learned effect estimates.
- The first layer's `x_in`, `n1`, `shared` and `bound` are identical for both actors asked under the same preceding passage because the final prediction-token input is identical; their 0/0 between-to-within ratio is **undefined**, not zero. At later layers the preceding carry produces actor-specific differences.

## Fixed model and exact execution

- Research branch `ncq/ar003-operator-transport-20261203`, based on AR-002 commit `10b95af0a`, stacked behind draft PR #4460 and S.59 #4459.
- Frozen UORBFY04 SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Hashes validated before every native original run. Original files remain on Wick, Mac scratch copies untracked.
- Original historical exposed S.59 identity-disjoint-from-current-gradient actors articles [1,4,5]; 3 × 2 value assignments × 2 fact orders × 2 actor queries = **24** original model replays, 12 source-identical reciprocal pairs, 12 order-reversal context comparisons per stage. Already exposed population, not a new blind bar.
- `#[cfg(feature = "butterfly-research")]` method on `ButterflyV4Model` reads a *clone* of the reference session through `forward_token_internal`, obtains the **actual original backward-pass layer cache** and computes the integer quaternion rotation, key/value binding and observer-unbinding outputs with the exact project's native primitives. It asserts gate-mixed carry and observer reconstruction equal the original reference cache, and inter-layer FFN+PKM composition equals the next-layer state.
- The trace returns integer `x_in`, `n1`, structured shared projection, previous carry, rotated carry, bound value, per-quaternion gate Q15, mixed carry, observer-unbound state, post-rotor residual, `n2`, FFN sum, PKM contribution, and each subsequent layer's `x_in`. Last-layer `x_next` intentionally absent because `x_pre_final` has already been modified by the original KV reader.
- No tracing logic is present when `butterfly-research` is disabled; none modifies production state. Entire original greedy reference and optimized prepared sessions are checked *for every token* of **all 24 prompts**: greedy, coarse/fine hidden states, all layer carry and KV memory match bit-for-bit.
- One original native Mac run produced **91 JSONL records, 15,578,234 bytes**; SHA256 `d2798a09354cc58858f6a5efed6547fb1129c351520964c5791f797333679102`. Second replay after focused source-only formatting was **byte-identical**.
- Independent Rust auditor operates exclusively on saved JSONL, not on the checkpoint. It independently verifies **36,864 gate values**, **147,456 quaternion coordinates** for mixture and observation, **122,880** inter-layer transition coordinates, **six** AR-002 final carry equivalences, **72** boundary ratio summaries; result **PASS**. Audit receipt SHA256 `c9c347718f0fe4e07b9c285708a707b14a1b37041c273c71dffa753967a346c6` (the original audit result; later re-run adds six transport descriptors and is the canonical receipt, check sha256sums).
- Independent proof-of-operator note: reference per-token tracing is a **clone-only diagnostic**; parity of the unmodified original reference/fast path is the primary forward contract. No original-model BPTT, GPU qualification or independent blind transfer demonstrated.

## Operator-resolved native measurement

For each stage, compare all 12 same-passage actor0/actor1 pairs by coordinate RMS, versus 12 same-actor fact-order reversal pairs (preserving actor-to-value assignments but changing physical predecessor context). Compute **mean between / mean within** for each native stage/layer. Ratios are not directly causal or monotonically comparable across differently normalized operators.

| Native integer stage | Layer 0 ratio | Layer 5 ratio |
|---|---:|---:|
| Incoming `x_in` | undefined (0/0) | 1.9925 |
| Normalized `n1` | undefined (0/0) | 2.0033 |
| Shared rotor/kv projection | undefined (0/0) | 2.2926 |
| Previous carry | 15.6323 | 1.2907 |
| Quaternion-rotated carry | 15.6306 | 1.3930 |
| Key/value bound value | undefined (0/0) | 2.4220 |
| **Gated mixed carry** | **12.3208** | **1.3224** |
| Quaternion-observed/unbound | 12.3201 | 1.3754 |
| Post-rotor residual | 12.3201 | 1.6487 |
| Normalized `n2` | 12.0921 | 1.7852 |
| FFN output | 11.7933 | 1.7877 |
| PKM output | 35.9606 | 1.2013 |

### Native contrast effect at the rotation and mixture cut

For each of the 12 same-passage actor-query pairs at each layer, compute distance of their **actual** `rotated` states divided by the distance of their actual previous-carry states, and distance of their actual `h_new` states divided by their actual `rotated` states. These *mean of per-pair ratios* are distinct from the between/within ratios above.

| Layer | Mean rotated / previous actor contrast | Mean gated mixed / rotated actor contrast |
|---|---:|---:|
| 0 | 1.000002 | 0.607463 |
| 1 | 1.014590 | 0.839321 |
| 2 | 1.020352 | 0.847544 |
| 3 | 1.045870 | 0.811924 |
| 4 | 1.056337 | 0.846035 |
| 5 | 1.117149 | 0.935869 |

Each denominator was strictly positive in all **72** actual pairs; zero previous-contrast cases = 0. All six measured mean mix/rotation contrast ratios are below 1, while rotation/previous contrast is close to or above 1. This implicates the mixture boundary as **a candidate** for a causal cut, not a validated root cause.

The gate Q15 mean at layers 0–5 was approximately [15282,10867,10079,11675,13336,13770] across 24 prompts and all 256 quaternions. These are integer write proportions, not a conventional attention softmax.

## Constraints and inference

No source-address oracle, actor-specific grammar, non-geometric runtime, dense matmul, banned squash, GPU training, saved trained checkpoint or sealed S.21 TEST access. Floating RMS is only in separately compiled standalone evidence audit, outside model/operators.

**The closest falsifiable next action** is a research-only **gate-specific causal intervention** that holds the same stored source keys/query at downstream source election, varies only the gate (or its activation) at a named layer and timestep under the original native state, and observes whether source-pair preference changes. An intervention that merely increases Euclidean separation without improving the source margin does *not* qualify. Preserve prediction-only supervision for any later trainable mechanism and test ordinary unpaired language controls before promotion. Likewise compare direct reader query-key alignment to any gated intervention to distinguish transport from reader bias.

Original evidence supports *where* contrast changes; it cannot yet prove *why* reciprocal source selection fails. That remains open.
