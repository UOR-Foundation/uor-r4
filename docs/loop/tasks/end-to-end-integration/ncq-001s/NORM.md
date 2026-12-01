# NCQ-001S.4 | Frozen native key magnitude and query alignment

**Authority:** diagnostic only, Mac CPU, original frozen NCQ checkpoint `kv-ptr.uorbfy04` (SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`), original Codex-4403 complete dialogue prefixes, exact shared-prefix clone. Same historically exposed 32 question pairs / 64 sides as S.2 and S.3. No fitting, checkpoint modification, production serving change, or model promotion. PR deferred.

Native source: `crates/uor-r4-native-vector/examples/ncq001s_norm.rs`. Replays `ButterflyV4Prepared::step_greedy`; independently validates original all-key scores, top-K selection and sparse weights against the native cache before measuring magnitude/alignment. Uses integer squared Euclidean key and query norms and integer dot products; floating-point cosine is **offline diagnostic only**, not part of model inference. The algebra is applied to the exact first `KV_KEY_DIM` of the native projected query, the actual coordinates scored by `kv_forward`. The query and key magnitude decompositions represent squared Q15 coordinates and are not calibrated semantic measures.

Reproduce:

```sh
cargo test -q -p uor-r4-native-vector --example ncq001s_norm
cargo run -q -p uor-r4-native-vector --example ncq001s_norm -- ~/uor-r4-ncq-inputs/001s ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 > /tmp/ncq001s-norm.jsonl
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/norm-summary.py /tmp/ncq001s-norm.jsonl
```

Complete findings, 64/64 exact native selection-parity cases: winner source step 4 occurred 62/64; step 5 occurred 2/64. Winner's key magnitude exceeded the correct answer key in **39/64**, not all cases. Winner's cosine alignment with the actual final question query exceeded the correct answer's in **63/64**. Median winner/key norm ratio was **1.049**, median winner cosine **0.507**, median correct-answer cosine **0.041**, and median alignment gap **0.479**. Gold key-magnitude rank median **66**, gold score rank median **57.5**. Split counts and exact medians are preserved in `norm-summary.jsonl`; all per-case details in `norm.jsonl`.

**Interpretation:** These frozen scores are primarily distinguished by query/key directional alignment, rather than a sufficient explanation based on larger early key norms alone. The winner-versus-gold comparison does **not** show whether replacing dot-product ranking by cosine ranking would correct the answer among *all* keys. The winner is chosen by the dot product, so comparisons against that selected maximum are conditioned on the winner and must not be mistaken for causal evidence of why it learned this direction. It remains possible that key evolution, prefix framing, shared token identities, recurrent initialization, or learned projections cause early-key directional attraction. Controlled same-passage positional shifts and full-key cosine ranks are required before attributing causation. Do not tune these previously exposed rows.
