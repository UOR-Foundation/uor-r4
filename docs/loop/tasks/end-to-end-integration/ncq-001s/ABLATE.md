# NCQ-001S.9 | Frozen query/key ablation of shared framing-derived key

**Status:** owner Mac CPU, isolated research checkout; no production change, no native serving change, no fitting, no checkpoint mutation, no GPU qualification, no PR. Frozen NCQ model SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`. The 64 original SQuAD question-side prefixes, 32 pairs, were verified previously against the original manifest. This dataset is historically exposed, not prospective qualification. The model is **not** Codex-4403's fitted source reader.

**Counterfactual:** `crates/uor-r4-native-vector/examples/ncq001s_ablate.rs` steps each original prefix through the unchanged native CPU `ButterflyV4Prepared::step_greedy`. It independently recomputes all original visible memory scores via `kv_score` and asserts parity with the native top-eight addresses, score ordering, and integer `kv_sparsemax` weights (64/64 sides). It then removes **only the original memory entry associated with token step 4** from an *offline copy of the final candidate score set* and reranks exactly the same remaining scores under the native tie rule. Integer sparsemax is applied to this counterfactual shortlist. The frozen query, keys, raw scores for surviving entries, recurrent state, output proposals, and source occurrence mapping remain unchanged. This is NOT a serving intervention: the model is not stepped again after key removal, and no counterfactual generated answers are claimed.

Run:

```sh
cargo test -q -p uor-r4-native-vector --example ncq001s_ablate
cargo run -q -p uor-r4-native-vector --example ncq001s_ablate -- ~/uor-r4-ncq-inputs/001s ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 > /tmp/ncq001s-ablate.jsonl
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/ablate-summary.py /tmp/ncq001s-ablate.jsonl
```

All 32 pair records completed, 64 native-side parity assertions passed and the runner exited 0. One target (ID 74) is itself at memory entry step 4, so after ablation it is **ineligible** and excluded from paired gold-rank/support comparisons, leaving **63** eligible source targets. All 63 original and counterfactual gold ranks are recomputed from the exact same integer scores, with deterministic earlier-entry ties.

| Metric, 63 eligible sides | Native frozen | Offline without entry 4 |
|---|---:|---:|
| Correct original occurrence in top eight | 3/63 | **3/63** |
| Positive sparse weight to correct occurrence | 0/63 | **2/63** |
| Median correct occurrence rank | 58 | **57** |
| Correct occurrence at rank 1 | 0 | **1** |

The counterfactual replacement winner is original step 5 in **19/64**, another step at or before 8 in a total of **23/64**, and later source steps in the remaining **41/64**. Removing the single framing-derived key does not simply move every case to the adjacent early key, but it also does not improve the principal top-eight source-retrieval ceiling. Fit-side gold top-eight remains 0/32, historically held eligible remains 3/31. Full per-side winners, rankings, and original native top-four scores in `ablate.jsonl`; deterministic split summaries in `ablate-summary.jsonl`.

**Conclusion:** The extraordinarily frequent step-4 winner is a genuine geometric attractor in the frozen checkpoint, but **it is not the sole cause of incorrect source election**. Removing it alone leaves correct source top-eight retrieval unchanged. The failure involves competition against many other source entries and inadequate question-dependent discrimination, not just one framing-derived memory key. The sparse support change 0 to 2/63 is an offline counterfactual calculation only, not demonstrated language performance. This is a negative control and **does not license suppressing step 4 in serving**.

**Next mechanism study:** inspect all-key score distributions and gold-versus-largest distractor gaps under controlled paired-question swaps, identify whether the query projection carries correct occurrence information at all, and investigate recurrent/state/key operator alignment on prospectively separated populations. Preserve ordinary dialogue, partner/EOS, retained facts, source-address eligibility and learned-release gates before any promotion. No tuning or training on these historically exposed evaluation rows.
