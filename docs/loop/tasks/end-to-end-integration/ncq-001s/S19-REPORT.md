# NCQ-001S.19 | Exact source-key provenance and projection alignment

**Disposition: native mechanism measurement COMPLETE, question/source binding NOT qualified.** Original V4 CPU code unchanged. The 10 S18b synthetic articles, both source orders, two questions each (40 ordinary full-prompt replays) are already exposed; this is offline **retrospective** analysis, not independent test or training. Implementation in `s19/src/main.rs`, full 10-row nested raw evidence `s19/evidence/projection.jsonl`, reproduced split summary `s19/evidence/SUMMARY.jsonl`, independent receipt validator `s19/analyze.py`. Preregistered question and fixed three readouts in `S19-ORDER.md` before executing. The checkpoint and pinned tokenizer are unchanged.

## Native mechanism, assertions and hypotheses

In `crates/uor-r4-native-vector/src/butterfly_kvread.rs`, at source token step `t` the memory entry is the **preceding step's `wk` projection** paired with the **current token's value and identity**. The final question read is scored as integer `kv_score(q_t,wk_{t-1})`, selecting native top eight, then sparsemax. Its two butterfly projections `wq` and `wk` have distinct trainable parameters, even though each sees the same normalized recurrent vector at a given step.

This study replayed the original 40 ordinary prompts with `ButterflyV4Prepared::step_greedy`, capturing every source word's original native memory entry key and the **exact `kv_last.c_out[..64]` and `kv_last.q_out[..64]` from the immediately preceding step**. It asserts every 200 original source keys equals the predecessor `wk` vector bit-for-bit, with exact source step and token identity; it also verifies native final query, all-memory scores, selected top-eight addresses, scores and `kv_sparsemax` weights for all prompts. Paired questions must have identical original source keys and preceding context queries when the visible passage is identical. Full original-source ranks and score margins reproduce the archived S18b final-boundary native results for **20/20 source-order conditions**.

Without modifying state, parameters, memory or serving, it then applies exactly three offline readouts to the **same frozen final query and same original source occurrence population**:

1. `native_wk`: unchanged **integer** native final query against predecessor `wk` context keys.
2. `cosine_wk`: offline **floating-point cosine** between the frozen final query and same predecessor `wk` keys (not production score).
3. `same_context_wq`: predecessor **`wq` query-projection vectors instead of predecessor `wk`** as candidate keys, still using exact native integer score (offline counterfactual, NOT a serving proposal).

The gold original source address was used **only after** native replay for ranking/paired outcome and not in the query or source construction. Ties use lower original candidate position. No gradient fitting, decoder change, symbolic role matching, softmax, transformer or dense runtime matrix multiplication was introduced.

## Complete measured results (20 source-order conditions, two questions each)

| Diagnostic readout | Gold source rank 1, question A | Gold source rank 1, question B | Both correct source occurrences top eight | **Strict reciprocal source selection** |
|---|---:|---:|---:|---:|
| Native integer `q·wk` | 0/20 | 0/20 | 20/20 | **0/20** |
| Offline cosine over `wk` | 0/20 | 0/20 | 20/20 | **0/20** |
| Offline integer `q·wq(context)` | 4/20 | 7/20 | 19/20 | **0/20** |

Across the 20 passage-order conditions, 200 source entries passed bit-exact key provenance; **0/200** paired predecessor `wq` and `wk` vectors were identical. Mean of the per-condition predecessor `wq`-versus-`wk` source-key directional cosine averages was **+0.10014**. Thus the operators demonstrably produce distinct representation geometries for the same trunk context, but this fact does **not** explain source semantics or establish that numerical mismatch is the *cause* of poor retrieval.

The native paired contrast was positive in **6/20** conditions, normalized `wk` contrast in **7/20**, and `wq(context)` contrast in **9/20**. Paired relative improvement is insufficient for full source correctness; every readout had **zero strict reciprocal selection** on this roster. Source keys are typically available (top-eight) in these short passages, so increased rank-one counts with a changed candidate projection are not demonstrated question-dependent factual grounding. TEST is the same two S18b articles exposed in the previous experiment; counts must not be marketed as newly held-out.

## Interpretation and further work

**Proven:** correct key-lag provenance at 200 measured original source entries, strict original native scoring parity, and substantial representation differences between the learned query and key projections of the same prior context. **Not demonstrated:** that exchanging the projection or cosine normalization repairs the actor-to-value binding, that the current query projection can learn arbitrary semantic bindings from token-only loss, or that natural chat, partner/EOS and self-fed fact retention improved.

The next native learning study should target **source-specific query/key credit assignment and operator alignment**, with a new fully sealed natural-language TRAIN/DEV/TEST split and a genuinely supervised original address objective wired into the native recurrent training implementation, rather than an offline key identity oracle or hand-coded posthoc ranking patch. Preserve original native integer train/serve parity, matched compute baselines, multi-seed fitting, positive/negative source-label controls, original partner-prose, permission, EOS, and long-lived fact gates. No production readout change is licensed by this experiment.

## Reproduce

```sh
cargo test -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s19/Cargo.toml
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/s19/analyze.py
# Retrospective native replay, NOT a new fresh TEST:
cargo run -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s19/Cargo.toml -- ~/uor-r4-ncq-inputs/tokenizer.json ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 > /tmp/ncq001s19.jsonl
```

Model SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; tokenizer SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`; archived raw S19 evidence SHA-256 `3d883b5a522ceed7edf0f12f2c328f6f98dd98db731606d69f18b88b563a2831`. No trained checkpoint or production path modified.
