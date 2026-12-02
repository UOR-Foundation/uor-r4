# NCQ-001S.10 | Native paired-question discrimination on identical source keys

**Authority:** owner Mac CPU only; isolated research branch `ncq/001s-holistic-mechanism-20261201` based on `ed6d901b89ee99d08987f278b884547b660ced6c`. Frozen original NCQ `kv-ptr.uorbfy04` checkpoint SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`. Codex-4403 original complete dialogue prefix projection SHA-256 `e9e31fb4c76bb49d75cbf4eed1702053b147ca08ecd3afeb9dfedcb3e9a10d7e`. Manifest and `truth.jsonl` member SHA-256 verified locally, and all 128 individual prefix-token SHA-256 identities verified again before reporting. This population of SQuAD human questions was **previously exposed to research fitting** and must not support a claim of prospective generalization. No fitting, model update, production modification, new PR, or GPU authority requested.

## Design and causal controls

`crates/uor-r4-native-vector/examples/ncq001s_pair_scores.rs` uses actual `ButterflyV4Prepared::step_greedy` to replay each of **32 same-passage question pairs** (16 historical fit and 16 historically held). It steps their identical complete dialogue prefix once, clones the native session, and processes each distinct question suffix with the unchanged checkpoint. The final question-conditioned native integer sparse-read queries are different in 32/32 pairs. All original token source keys in the shared prefix are checked to be **bit-for-bit identical** across the two final sessions; original source IDs and both published gold start positions are checked to be within that shared causal key population. No target information enters native generation. Native `kv_score`, top-K indices, sorted scores, and `kv_sparsemax` weights are recomputed from the actual final state and required to match the unchanged native cache on **64/64** sides. Both gold source targets exist and have distinct original source steps in every pair.

The diagnostic then evaluates **both actual final queries against the exact same fixed shared key population**. For each gold occurrence, it compares its rank under its own true question versus the other question, holding the entire candidate source-key population constant. Separately it checks the two reciprocal pairwise score preferences, and the paired contrast

\[
D = [E(q_A,k_A)-E(q_A,k_B)]-[E(q_B,k_A)-E(q_B,k_B)].
\]

Positive \(D\) means the question change increased preference for A relative to B; it does not imply either answer outranks every distractor. The frozen native full-memory top-eight and sparse weight are retained as independent checks. Score gains across queries are reported but require caution because different query magnitudes can change absolute score scales; relative margins and fixed-population ranks are the primary controls.

## Complete measured results

| Measurement | Fit (16 pairs) | Historically held (16 pairs) | Total (32 pairs) |
|---|---:|---:|---:|
| Distinct final native queries | 16 | 16 | **32** |
| A's gold rank improves under question A versus B | 7 | 4 | **11** |
| B's gold rank improves under question B versus A | 6 | 7 | **13** |
| **Both** gold ranks improve under own question | 2 | 2 | **4** |
| Both answer-vs-partner score margins positive | 1 | 0 | **1** |
| Paired query contrast \(D>0\) | 8 | 6 | **14** |
| Paired query contrast \(D<0\) | 8 | 10 | **18** |
| Identical top-ranked source key in both question variants | 14 | 16 | **30** |
| Original gold occurrences in shared-source top eight | 0/32 | 4/32 | **4/64** |
| Original gold occurrences in native full-memory top eight | 0/32 | 4/32 | **4/64** |
| Native gold occurrences with positive sparse support | 0/32 | 1/32 | **1/64** |

Median correct-source rank within only the fixed **shared** source candidates: **45** across all 64 evaluations; median fixed shared-key count per question pair **119**. The first-content framing-derived source key was the top shared candidate for *both* question variants in **30/32 pairs**. This differs from asserting all 32 pairs have the exact same winner: two pairs changed winner. Complete source-side scores, ranks, reciprocal margins, query L1 distances, and contrast values are preserved in `pair-scores.jsonl`; deterministic summary in `pair-score-summary.jsonl`.

## Interpretation and remaining uncertainty

The frozen native trunk and read query are demonstrably sensitive to a changed question, but **this question dependence rarely reorders the original source keys to promote both requested answers**. Merely observing a nonzero recurrent or query-state difference is not sufficient evidence of semantically useful attention. The 14-to-18 split of question-conditioned contrast signs offers no compelling directional signal on this exposed panel. No causal attribution to the learning algorithm, recurrent initialization, word embeddings, score function, data sampling, or projection is established from this read-only study. The four successful paired-rank improvements are also not demonstrated language-generation wins. Native serving remains unchanged.

**Qualified research interpretation:** The earlier first-content-key attraction is real but is not the whole failure (S.9). The question-conditioned geometry also lacks robust discrimination against the remaining source occurrences on the same passage; this is an observed property of this checkpoint and historic cohort, **not an impossibility theorem for geometric attention architectures**. The paired-question key control narrows what future learning or representation studies need to improve.

## Follow-on falsification, no premature fix

A distinct NCQ-001S.11 offline **source-geometry capacity** control should compare gold-key separability with a target-conditioned query constructed only for diagnostic analysis, never serving, and contrast it against frozen learned-query discrimination. If the native key geometry itself cannot separate the targets even with a controlled oracle query, study representation capacity. If it can but learned questions do not produce corresponding direction, study query projection/training. Use fresh, prospectively separated source values and ordinary-language/partner/EOS retention gates before any model promotion. No tuning, hand-crafted target role features or benchmark-specific serving patches.

## Reproduce

```sh
cargo test -q -p uor-r4-native-vector --example ncq001s_pair_scores
cargo run -q -p uor-r4-native-vector --example ncq001s_pair_scores -- ~/uor-r4-ncq-inputs/001s ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 > /tmp/ncq001s-pairscores.jsonl
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/pair-score-summary.py /tmp/ncq001s-pairscores.jsonl
```
