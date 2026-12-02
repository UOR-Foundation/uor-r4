# NCQ-001S.5 | Full-key cosine ranking, frozen diagnostic

**Authority:** local Mac CPU, frozen original NCQ `kv-ptr.uorbfy04` SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; manifest-verified original dialogue prefixes (32 SQuAD pairs / 64 sides). The historical fit and development cohorts have prior experimental exposure. NO native serving change, model training, attention replacement, checkpoint rewrite, promotion or new PR.

The diagnostic enumerates **all** visible original source keys at the end of each intact, paired user prompt. It first asserts exact parity with native `kv_score`/top-K/`kv_sparsemax` and the original emitted opening. Separately, it ranks all keys by the floating-point *offline* cosine between the native query and key (tie broken by earliest original address). Unlike the earlier winner-versus-gold cosine comparison, this does not condition ranking on the dot-product winner; it measures the complete cosine ordering of every visible key. Only native integer operations are involved in model inference. See `crates/uor-r4-native-vector/examples/ncq001s_cosrank.rs`, and `cosrank.jsonl`.

Run:

```sh
cargo test -q -p uor-r4-native-vector --example ncq001s_cosrank
cargo run -q -p uor-r4-native-vector --example ncq001s_cosrank -- ~/uor-r4-ncq-inputs/001s ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 > /tmp/ncq001s-cosrank.jsonl
```

Completed CPU execution produced **32/32 pairs** and passed the native per-side parity assertions **64/64**. Native dot-product winner came from original prefix step 4 in 62/64 and step 5 in 2/64. The independently ranked cosine winner was original prefix step 4 in **64/64**. The two rankings agreed on the winner in 62/64. Gold source occurred in native dot-product top eight **4/64** and cosine top eight **3/64**, cosine top one **1/64**; median gold rank was **57.5** native versus **58.5** cosine. Fit cosine top eight 0/32; historically held cosine top eight 3/32. Every verified projection prefix begins `[0,55,2728,28]` and source step 4 is its **first content token**, not a dialogue framing token. The repeated winner thus concerns first-content key attraction, and not merely a fixed special-token prefix.

**Rejection:** simple cosine ranking does not cure the first-content attraction or the correct-source election bottleneck on this historically exposed dataset. It cannot establish whether directional attraction is caused by learned projections, recurrent initialization, content-relative position, or data composition. Floating-point cosine is a controlled *offline diagnostic*, not proposed inference architecture. Next controlled intervention should shift positions of ordinary content while leaving the actual question and answer unchanged, then compare geometric winner identity, gold rank and original-token output; any shifted sequence is out of the original training distribution and must be labeled diagnostic rather than a natural-language score.
