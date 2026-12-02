# NCQ-001S.11 | Source-key separability versus learned question-query failure

**Status:** owner Mac CPU-only diagnostic, complete frozen 32 historical SQuAD question pairs / 64 sides. No fitting, no checkpoint change, no serving change, no GPU qualification, and no PR. Original checkpoint SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`. Input projection and 128 original prefixes were previously hash-verified. The dataset is historically exposed, not prospective. Research implementation `crates/uor-r4-native-vector/examples/ncq001s_capacity.rs`; raw per-case outcomes `capacity.jsonl`, deterministic aggregate `capacity-summary.jsonl`.

## Experimental design and essential oracle caveat

For each paired-question history, run the actual unchanged native `ButterflyV4Prepared::step_greedy`, cloning the session at the identical causal prefix, and verify that each original source entry key is identical across both question variants. Recompute and assert native integer `kv_score`, original top-eight indices and `kv_sparsemax` weights from the frozen final query on every side. This is exactly the serving geometry and no reference answer enters the native replay.

After replay, read the annotated correct original source address **only in the offline analysis**. Construct a target-conditioned oracle query by taking that source address's frozen 64-dimensional key. This oracle explicitly uses the correct answer position, which is information unavailable to normal serving. Evaluate its exact integer dot-product score against **all** source keys and, separately, offline cosine similarity against all those keys, preserving earlier-address ties. Also enumerate exact duplicate vectors and the distinct partner answer key. The oracle is NOT a learned question-to-key computation and must not be used as a model-performance or semantic-comprehension result. The cosine calculation is offline floating-point diagnosis only, not proposed runtime architecture.

## Complete results

| Measurement | Fit (32 sides) | Historically held (32 sides) | Combined |
|---|---:|---:|---:|
| Gold key distinct from all other shared keys | 32 | 32 | **64/64** |
| Gold key distinct from paired alternative | 32 | 32 | **64/64** |
| Oracle cosine key-as-query ranks gold #1 | 32 | 32 | **64/64** |
| Oracle integer dot-product ranks gold #1 | 28 | 28 | **56/64** |
| Oracle integer dot-product ranks gold in top eight | 32 | 32 | **64/64** |
| Actual learned query ranks gold in shared-source top eight | 0 | 4 | **4/64** |
| Median actual learned source rank | 54.5 | 38 | **45** |

The oracle cosine margin over the strongest rival was strictly positive for all 64 sides, with a **minimum 0.00647** and median **0.23715**. Those values are conditioned on a gold-key oracle query. A native dot product can favor a different, larger-magnitude key even when the oracle points exactly toward the gold key, explaining why dot-product oracle rank #1 was 56/64 rather than 64/64. Its top-eight score-rank capacity still reached 64/64. All native selection and source-key consistency assertions passed.

## Scientific interpretation

On this finite original-key population, the learned 64-coordinate source keys are **not intrinsically collapsed or identical at the correct answer positions**. An explicitly address-informed query has enough geometric discriminatory capacity to identify all 64 via cosine and place all 64 in the top eight via the native dot-product scorer. This rejects the narrow explanation that the frozen source-key geometry cannot distinguish these exact labeled occurrences *even with target information*. It does **not** show the keys encode semantic answer roles or that a question-conditioned learner can discover the proper key. Conversely, the frozen native queries elevate only 4/64 labeled targets into the top eight, supporting a serious question-to-retrieval-direction failure on this exposed panel. These observations are properties of one checkpoint and one previously seen population, not impossibility theorems or generalization claims.

The next investigation should focus on **learning and alignment of question-conditioned retrieval directions** (query projection, loss/election supervision, recurrent features, candidate competition), with separate negative controls for label leakage, question exchange, positional shortcuts, and held-out fresh source values. The 8/64 oracle dot-product first-rank misses also justify a later native key-magnitude/direction sensitivity study, but simply switching to cosine or suppressing framing-derived entries has already failed as a non-oracle repair in S.5 and S.9. Do not alter production serving based on this diagnostic. Retained facts, partner prose/EOS, source-address continuity, and self-fed release remain qualification gates.

## Reproduction

```sh
cargo test -q -p uor-r4-native-vector --example ncq001s_capacity
cargo run -q -p uor-r4-native-vector --example ncq001s_capacity -- ~/uor-r4-ncq-inputs/001s ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 > /tmp/ncq001s-capacity.jsonl
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/capacity-summary.py /tmp/ncq001s-capacity.jsonl
```
