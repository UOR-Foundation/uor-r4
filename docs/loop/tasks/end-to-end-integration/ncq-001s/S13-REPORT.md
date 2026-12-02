# NCQ-001S.13 | Bounded prospective source-disjoint query learning

**Disposition:** **NEGATIVE for grounded reciprocal source selection.** Implemented and executed natively on the owner Mac on the isolated research branch, with real original V4 frozen prepared inference and an independent bounded integer query adapter trained only on a new synthetic TRAIN population. A previously sealed DEV selection was frozen before TEST was opened exactly once. No changed production runtime, no modified checkpoint, no GPU fit, no PR and **no language capability promotion**.

The pre-run order was committed separately as `0b7b5ae4e` before this test code and training. The 30-article corpus, split constants and arms are fixed in the reproducible Rust program at `s13/src/main.rs`, using the pinned original `tokenizer.json` SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` and frozen `kv-ptr.uorbfy04` SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`. The complete frozen test manifest is archived in `s13/evidence/TRAIN-DEV-LOCK.json`, SHA-256 `0b80cc8e81b02cb13bbea9a05d522fc3bc7791a8c936d8dbbbb9987b57304ba8`. The `TEST-OPENED.lock` records this exact manifest digest. The manifest and one-time TEST receipt are independently cross-checked by `s13/analyze.py`.

## Population and training

- **TRAIN:** 18 previously untested synthetic two-fact articles, 36 ordinary-language questions; **DEV:** 6 different articles / 12 questions; **TEST:** 6 different articles / 12 questions. Each article has two distinct actor/answer facts in the same context and one real question about each actor. The answer value never occurs in its question. Actor names and answer *whole words* are disjoint across all three rosters by construction and Rust tests. Their BPE subpieces are not necessarily disjoint. The task is a *new small synthetic value transfer diagnostic*, **not new unexposed human chat**.
- Actual V4 `ButterflyV4Prepared::step_greedy` runs every full literal-role-v2 original prompt; `kv_score`, native top-eight picked indices and integer sparsemax weights are independently checked against `kv_last` for every input, preserving source key/address identity. The trained adapter sees only the frozen question-conditioned 64-coordinate `q_out`; it uses original source keys and integers but never the gold address at evaluation. Source start addresses are required **only for TRAIN updates or offline DEV/TEST scoring**. The decoder and copy mechanism are not changed or replaced.
- The adapter has only 192 integer parameters, applying a **diagonal + cyclic-neighbor + bias** coordinate transformation, no dense runtime matrix multiplication or softmax. Training uses bounded integer source-contrastive hinge/perceptron-style updates from each supervised TRAIN gold address versus that example's strongest rival. It is an *external source-rank adapter*, **not a gradient update of native V4 `wq`, recurrent layers or end-to-end SFT**.
- Arms are **frozen** (zero updates), **aligned** (correct TRAIN address labels), and **exchanged** (the other fact's TRAIN address used as the label). Matched original TRAIN examples, update budget and seed 11/23/37 for aligned and exchanged. Candidate epoch set `[0,1,2,4,8,16]`. DEV selects via top-eight, reciprocal pair success, rank-one and mean-rank priority, with earlier epoch on ties. The selected **aligned** epoch was 16 for all seeds; selected **exchanged** epoch was 8 for all seeds. Only after all choices and digests were sealed was TEST processed once with the same compiled instrument. The `question_blind_control` evaluates an arm under question-A's query for both questions of each article.

## Results

| Metric | Frozen | Aligned (all 3 seeds) | Exchanged (all 3 seeds) |
|---|---:|---:|---:|
| DEV: gold original source key in top eight /12 | 10 | **12** | **12** |
| DEV: correct source at rank 1 /12 | 0 | **6** | **6** |
| DEV: articles with both mutually correct source preferences /6 | 0 | **0** | **0** |
| **TEST: gold in top eight /12** | **10** | **12** | **12** |
| **TEST: correct source at rank 1 /12** | **0** | **4** | **5** |
| **TEST: both questions favor their correct source over alternate /6** | **0** | **0** | **0** |
| TEST: mean gold source rank | 5.333 | 1.833 | 2.167 |
| TEST: rank-one under question-blind negative control /12 | Not run | **6** | **5** |

These results are **not six independent TEST repetitions**: the same fixed twelve TEST questions were evaluated once under six preselected parameter artifacts (three seeds per trained arm). The fact that all three seeds agree on each arm does not enlarge the denominator. Rank-one and top-eight results can rise for the wrong reason: the source passage is short, and a common position/distractor bias can be learned even with exchanged labels or a question-blind query. No native EOS, self-fed language, copy-release or retained-fact acceptance is claimed; those remain unsatisfied release gates.

## Interpretation

The aligned adapter improves *raw candidate rank and top-eight inclusion* on the sealed synthetic TEST. But the **exchanged TRAIN-label control is at least as good at TEST rank-one selection**, and both arms obtain 0/6 reciprocal two-question source selections. The question-blind control has similar or higher rank-one selection. Therefore the fitted coordinates **do not demonstrate binding a changed question to the correct source occurrence**. Because all arms use a very restricted, external coordinate adapter on a small synthetic task, this result neither establishes nor rules out learning correct query directions by the full geometric model with lawful supervised credit.

The previous S.12 offline oracle was given the gold source address and cannot count as a real learned inference result. S.13 is the first separate-source prospective learning and single-open TEST control, and its **negative controls reject promotion**. The old SQuAD human-question data were excluded from all fitting and test selection here. Further progress requires a training operator that actually connects source-address credit to native recurrent query formation, with new source-value-disjoint passages, a proper multi-seed and matched compute baseline, exact physical CUDA/native-CPU replay, and original fact/partner/EOS gates. Do not tune this now-open TEST set.

## Reproduction and custody

Run from the isolated checkout `~/uor-r4-ncq-001s`. The first-stage `train` command refuses to overwrite an existing manifest. The second-stage `test` refuses to reopen an existing TEST lock. **Do not rerun TEST against the saved lock or reinterpret it as a fresh test.** For future reproductions, use an entirely new scratch directory and count any repeat as replication of a known exposed panel, not prospective testing.

```sh
cargo test -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s13/Cargo.toml
# One-time original train/dev execution was:
cargo run -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s13/Cargo.toml -- train ~/uor-r4-ncq-inputs/tokenizer.json ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 ~/uor-r4-ncq-inputs/001s-13 ~/uor-r4-ncq-inputs/001s-13/TRAIN-DEV-LOCK.json
# TEST was subsequently opened exactly once with the same binary and seal:
cargo run -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s13/Cargo.toml -- test ~/uor-r4-ncq-inputs/tokenizer.json ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 ~/uor-r4-ncq-inputs/001s-13 ~/uor-r4-ncq-inputs/001s-13/TRAIN-DEV-LOCK.json
# Without executing a model or touching TEST again, check saved receipts:
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/s13/analyze.py
```

Raw TRAIN/DEV log, TEST log, selected adapter weights, split/text digests and original TEST-opened lock are committed under `s13/evidence`. `s13/target` is excluded from Git. The original V4 checkpoint is unchanged. The historical research worktree and primary `main` checkout were not modified.
