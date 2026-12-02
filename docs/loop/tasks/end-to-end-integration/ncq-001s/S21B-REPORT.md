# NCQ-001S.21b | Native WQ/WK optimizer parity and four real source-credit steps

**Disposition: native integer optimizer parity PASS; four-step update PASS; grounded reciprocal source binding FAIL.** Run on the owner's Mac from frozen original V4 checkpoint. This is a bounded **one-article engineering diagnostic**, not a new held-out TEST or proof of language-model learning. The original S21 TEST remains unopened. No main, serving, original checkpoint, language-head parameters, recurrent trunk weights, or GPU path was modified.

## Registered experiment and implementation

`S21B-ORDER.md` was committed before the instrument and run. The complete executable and roster were committed at `726ed37af` before execution. S21b uses one TRAIN article (source actor names Adela/Alaric and values arrow/balloon), both source orders and two identical-template questions per order. This is the first article of the S21 preregistered roster, now **exposed**, and never an independent qualification panel. Actual original token IDs, source addresses and native prepared state are used. Answer addresses enter only native training-credit and offline grading, never native inference.

A new `butterfly-research`-only `ButterflyV4Model::apply_research_source_wq_wk_step` method invokes the **same private native `adamw_update_slice_v4` integer operator** (not the S21 stand-alone approximation) for WQ and WK only, preserving original global parameter cursor and PRNG key, Q8 learning rate, deterministic stochastic rounding, Q12 scaling, moment updates, clipping and decay. Other model arrays are never updated. In the five-step seeded Rust parity test, the scoped WQ/WK weights **and every WQ/WK Adam first and second moment buffer** matched a full `apply_adamw_step` reference at each step. The reference may decay unrelated weights, so comparison is confined to WQ/WK; the scoped model also asserted original non-WQ/WK model content unchanged. This proves optimizer parity for the tested fixture and seed sequence, not all possible inputs or GPU.

The standalone S21b instrument replays the complete *actual* native V4 prepared model after every optimizer update, collects true original source-key occurrences, feeds supervised original address to S20 credit, follows genuine native reverse-mode butterfly WQ/WK adjoints, and updates through the exact private native optimizer. There is no stale-cache substitution, no decoder patch, no source identity feature at inference, and no runtime matrix multiplication/softmax. The experiment uses fixed four steps for `correct`, `exchanged` (partner answer as target), and `disabled` (no credit) arms, all starting from identical frozen original checkpoint. Training weights exist only in memory and were not saved as a production checkpoint.

## All measured results (one already exposed TRAIN article, four questions)

| Arm | Parameter changed? | Correct source rank 1 after 4 steps | Mean source rank after 4 steps | Strict reciprocal two-question selection under both orders |
|---|---|---:|---:|---:|
| Frozen original | No | 0/4 | 5.75 | 0/1 |
| Correct source-address credit | **Yes** | **3/4** | **1.25** | **0/1** |
| Exchanged source-label credit | **Yes** | **2/4** | **1.50** | **0/1** |
| Disabled source credit | No | 0/4 | 5.75 | 0/1 |

Correct-credit rank-one progression after steps 1, 2, 3, 4: **0, 0, 1, 3** out of four. Exchanged-label progression: **0, 0, 1, 2**. Disabled remained 0/4. Every active arm's stored WQ/WK parameter digest changed at each optimizer step, while all non-WQ/WK model contents remained hash-identical. The source-only loss was nonzero on each actual trained update. Exact native prepared scoring, top-K, sparsemax and previous-step source-key provenance were checked during replay. The original source model SHA-256 remains `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`.

## Interpretation

**What this proves:** the S20 source-address adjoints can be consumed by real R4 integer optimizer updates to the existing butterfly WQ/WK parameter arrays. Parameter changes survive immediate re-preparation and full native causal replay; an off-support gradient need not be disconnected. The 4-step bounded run completed with deterministic evidence and no unrelated model changes.

**What this does not prove:** semantic actor-to-value binding, generalization, production train/serve parity across CUDA/CPU, EOS correctness, retained fact/partner prose, permissions, or natural conversation. Both correct and intentionally exchanged source labels improve the elementary original-source rank. **Neither passes strict reciprocal binding**, so this is explicitly **not** a success in grounded retrieval. There are no prospective held-out model evaluations here; only one TRAIN article was examined. Do not optimize or tune against original S21 reserved TEST. An optimizer that improves arbitrary source ranks under wrong labels needs a stronger discrimination and credit-assignment design, not a promotional claim.

## Custody and reproduction

- Original experiment contract: `S21B-ORDER.md`.
- Native exact optimizer method and Rust 5-step parity test: `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs` under `butterfly-research`.
- Causally faithful four-step native experiment: `s21b/src/main.rs` and registered roster `s21b/src/roster.rs`.
- All original 13 per-stage measurements: `s21b/evidence/one-article.jsonl`, SHA-256 `378e2d3f20fb7d24119e024634c7038c0291ae4353190562d29e29cd61e4e32d`.
- Independent offline evidence validator and summarized results: `s21b/analyze.py`, `s21b/evidence/SUMMARY.jsonl`.
- `cargo test -q -p uor-r4-native-vector s21b_scoped_native_adamw_equals_full_wq_wk_parameter_updates --lib` passed 1/1.
- `cargo test -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s21b/Cargo.toml` passed 1/1.
- Evidence validator reproduced exact saved summary with no model execution.

**Next:** a *new* prospectively sealed multi-article source-discriminative experiment with matched incorrect-label control, multiple seeds, fixed compute and strict both-orders reciprocal metric. Before opening TEST, verify no hidden query/key caching violates causal replay; prefer matched training-budget comparisons and audit actual CUDA/CPU parity. No checkpoint/release promotion until factual, partner, EOS and source permission gates all qualify.

## Retrospective correction on December 2

The registered real frozen S20 gradient was not compared against the full optimizer before the four historical intervention steps. The original parity result above applies to the five-step synthetic fixture. A later [finite comparison and receipt](../codex-4425/REPORT.md) fulfills the numerical check on the pinned S20 TRAIN gradient and documents the missed sequencing requirement. The original four-step outcome remains a bounded diagnostic.
