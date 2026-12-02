# NCQ-001S.18 / 18b | BPE-matched actor and source-order causal factorization

**Disposition:** **NEGATIVE for robust question-to-source binding under controlled actor token positions and source-order reversal.** This is a native Mac CPU measurement using the unchanged frozen V4 sparse geometry and the pinned tokenizer. No model fitting, production serving patch, GPU trial, PR, language improvement or EOS qualification occurred.

## Registered trial and failed first attempt

The initial S18 order, complete fully disjoint roster and executable were pinned in Git commit `3f3f26c36` before execution. After one article was written, the TRAIN/DEV preflight failed an **actor BPE token length/address mismatch** (actor-end step 27 versus 26), exiting 101 and writing **no pre-test seal**; no TEST article was opened. The failure was preserved unchanged in commit `3ee989260` (`S18-PREFLIGHT-FAIL.md`). This failed implementation is **not a valid evaluated arm** and was never retroactively patched.

A separately registered smaller experiment **S18b**, using only **20 distinct single-token BPE actor names and 20 distinct single-token BPE value words**, was committed under `5a9731a03` before any native data replay. It uses ten articles: six TRAIN, two DEV and two once-opened reserved TEST. The entire S18b actor/value roster is wholly **disjoint by word** from S13, S14, S17 and the failed S18 roster, verified against their original committed source files before preflight. BPE subpieces and generic question grammar are not guaranteed disjoint; for these actors and values, each is a pinned single token.

Preflight processing of all eight TRAIN/DEV articles (16 paired-source-order conditions; 32 ordinary prompts) finished with zero native assertion errors. The exact preflight code SHA-256, full roster identity, original frozen checkpoint/tokenizer hashes and stage-measurement records were sealed in `s18b/evidence/S18-PREFLIGHT.json` (SHA-256 `9af2e044a1f6391cad2a108311b781ab87b169b384c1a20883629e0021ff998a`), then committed under `dbdcd09c7` **before TEST opening**. TEST was opened once, creating the `TEST-OPENED.lock` bound to that preflight digest and processing exactly two new articles, each under both source orders and both actor questions. The lock and raw evidence are committed with this report.

Source code SHA-256 `5056289366bfd5a4d79d4a9ef3dc168d0fc2bf20c3704ad624bab25403995105`. Frozen model SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`. Pinned tokenizer SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Original TEST is now **exposed** and must not be used for selection or optimization.

## Experiment and native controls

Each synthetic article has two fact statements in exactly the format `ACTOR carried the VALUE.`, with two identically worded `What did ACTOR carry?` questions. **Both source sentence orders** are separately replayed for each article, preserving the actor-to-value association while changing original source addresses. In each order, the two actor question tokens occupy the exact same absolute position, and both the question mark and assistant marker are token-aligned. The full original source keys are asserted identical within same-order paired question variants; the swapped source order is a **different passage** and is never assumed to have bit-identical source keys.

All six actual native `kv_last.q_out` milestones are recorded, with original native `kv_score`, top-eight addresses, score order and integer `kv_sparsemax` independently asserted for every milestone. The primary measurement is **strict reciprocal** source correctness: for each article/order, question A must score A's actual original source occurrence above B's and question B must score B's actual original source above A's. A stronger cross-order criterion requires both source orders to pass at the final assistant boundary. Dot-product `Δq·Δk>0` is secondary and does not imply either individual source win. Full per-order original answer steps, actor-token position and post-actor suffix query L1 changes are recorded.

The post-actor suffix is *not* an arbitrary query patch. The actor-conditioned native recurrent state is advanced by the ordinary remainder of the question and the pending assistant marker with the checkpoint's unchanged operator. There is no causal state swap between different articles and no learned intervention.

## Full population observations

| Criterion | TRAIN (6 articles) | DEV (2) | Once-opened TEST (2) | All 10 |
|---|---:|---:|---:|---:|
| Reciprocal at actor-end, source A-before-B | 1 | 0 | 0 | **1** |
| Reciprocal at actor-end, reversed source order | 1 | 0 | 0 | **1** |
| Reciprocal at question mark, original order | 0 | 0 | 0 | **0** |
| Reciprocal at question mark, reversed order | 0 | 0 | 1 | **1** |
| **Reciprocal at assistant end, original order** | 0 | 0 | 0 | **0** |
| **Reciprocal at assistant end, reversed order** | 0 | 0 | 0 | **0** |
| **Reciprocal at assistant end in both orders** | 0 | 0 | 0 | **0** |
| Question A actor-stage source preference flips when source order reverses | 2 | 1 | 1 | **4** |

**Source candidate top-eight can mislead:** at the final assistant boundary, both correct source keys are within the passage-only top-eight on **10/10** articles in either order, while strict reciprocal answer discrimination is **0/10 in both orders**. A small candidate set can trivially admit both factual keys without making the query choose either according to the question. At actor-end, **both** correct keys are in the passage top-eight on 0/10 original-order and 2/10 reversed-order articles. The large stage dependence in top-eight is not a claim about final language generation.

For the two TEST articles, the actor-stage paired source contrast was positive on **2/2** original-order and **1/2** reversed-order articles. At final assistant marker it was positive on **0/2** original-order and **2/2** reversed-order articles, yet **neither order has any reciprocal success**. This is especially strong caution against treating aggregate positive directional contrast as sufficient for source binding.

The original 24/24 TRAIN/DEV ordinary prompt conditions and the once-opened 8 TEST ordinary prompt conditions completed. Every compared final state is native, with no parameter changes. Raw per-article values and stages are retained as JSONL; summary script rechecks cohort denominators, code/roster SHA, exact one-open lock, source-order matching, and S13/S14/S17/S18 word disjointness.

## Caveats and next step

The S18b panel is small: only **two TEST articles**. This cannot establish statistical significance or broad language generalization. Actor names and values are single BPE tokens here, an intentionally narrow diagnostic. The inherited `unrelated_key_dot` and `unrelated_key_cosine` fields are **not independent negatives**: the instrument passed the pair's own `delta_key` into those slots. The evidence validator explicitly asserts their equality with matched dot; exclude them from all independent-control claims. Question swap/identical prompt zero controls are mathematical identities, not randomized causal experiments.

**The robust conclusion is negative**: removing unequal actor BPE lengths and reversing source order still does not produce correct reciprocal source election at the final assistant boundary. The current recurrent geometry can carry different actor-conditioned states, but the learned query has not become a stable actor-to-value selector. The most informative next study should examine candidate source-key construction and learned projection geometry under controlled actor-token identity and candidate-key normalization without training on these opened rosters. Before future training, require a genuinely new natural-language fact corpus, a signed executable pre-run contract, independent GPU/CPU parity, train/DEV/one-time TEST with multiple seeds, and unchanged ordinary chat, source-address and EOS gates. Do not promote or patch serving based on this study.

## Reproduction

```sh
cargo test -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s18b/Cargo.toml
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/s18b/analyze.py
```

The real TEST lock prevents opening this exact sealed run a second time. Repeating the executable elsewhere reuses an exposed sample and is not a new prospective evaluation. No original checkpoint, tokenizer or primary main worktree was altered.
