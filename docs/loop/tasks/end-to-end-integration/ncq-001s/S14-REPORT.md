# NCQ-001S.14 | Paired question-binding geometry: prospective negative result

**Disposition:** **FAIL / research negative control**. We implemented and ran a new 30-article paired-question learning experiment natively on the owner's Mac, using the frozen V4 checkpoint and exact literal-role-v2 tokenizer, a 128-word bounded integer geometric adapter, three independent update-order seeds, aligned and exchanged-label training arms, one DEV-selection phase, and **one sealed TEST opening**. The original R4 checkpoint was not updated, no production inference was modified, and no PR is authorized. This research does **not** qualify M2, durable facts, source release, natural conversation, EOS, or any deployed model capability.

Pre-run method registration commit: `f8676c82f` (`S14-ORDER.md`). Observed original source-value words and actor names are wholly disjoint from the S.13 synthetic roster. TRAIN/DEV/TEST rosters are internally source-value-/actor-disjoint by construction and verified by Rust tests, but their *byte-level BPE subpieces* can overlap. This is a small **synthetic** question-binding population, not an unseen natural-language benchmark.

## Mechanism under test

The original V4 native `ButterflyV4Prepared::step_greedy` steps every real prompt, retaining all original source keys. We capture the native read query immediately after the end of the passage (`q_pre`) and after the full question plus assistant marker (`q_final`). Both are available without source annotations at serving. The **question-conditioned change** is computed coordinatewise as `q_delta = q_final - q_pre`, with native integer clipping, not softmax or learned symbolic role matching.

The only trained arm uses a 128-coordinate adapter, `q'[d] = q_delta[d] + A[d]*q_delta[d]/32768 + B[d]*q_delta[(d+1)%64]/32768`, with a fixed bounded integer paired-contrast update. No bias is allowed, so the transform is unable to add an independent article-constant vector. Gold original source addresses are used only in TRAIN updates and retrospective DEV/TEST grading. The exchanged-label control uses the exact same examples, seed schedule and update budget but reverses the desired A/B source answer labels. The passage alternates fact order across articles, preventing a fixed *first* or *second* fact from satisfying reciprocal pair grading.

The **primary metric is reciprocal selection**: both questions in an article must each give a strictly higher native-integer source score to their own source occurrence than to the other fact's occurrence. Source rank-one and top-eight among the original passage keys are secondary. The test also applies an identical question-A query to both questions as a question-blind negative control. Native original query/key scores, top-eight addresses, and `kv_sparsemax` weights are independently required to match the frozen actual operator on all ordinary prompt replays. No trained adapter is inserted into production serving or the native KV layer.

## Dataset, split and custody

- **TRAIN:** 18 articles / 36 questions. **DEV:** six distinct articles / 12 questions. **TEST:** six distinct articles / 12 questions. New actor names and novel carried-item values appear in two ordinary-language fact statements per article, with two different ordinary-language questions; the correct value is omitted from its question. Full tokenization is performed by the exact pinned tokenizer. No source index, value text, role ID or answer label is a serving feature.
- Checkpoint SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`. Tokenizer SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. TRAIN/DEV fit seal `2725e0fc019101f8190ee6a018836a74bc4ca490a7565bbff7b6857fa16001f9`. TEST text digest `960d98ad0ef0598c96309af617fc341a9e7525f40eacaa55b12ddb39630da3c6`. Original TEST was consumed **once**, recorded by `s14/evidence/TEST-OPENED.lock`. `s14/analyze.py` validates manifest, all chosen DEV checkpoints, original TEST one-time lock, cohort denominators, and test provenance from saved receipts without running the model or reopening TEST.
- The 3 seeds `11,23,37` use predetermined epochs `0,1,2,4,8,16`; DEV selection prioritizes reciprocal article success, rank-one and then top-eight, with specified rank and epoch tie-breaks. Selected aligned epochs were `16,4,4`; exchanged epochs `0,0,0`. These are not independent TEST rosters: each of the six retained adapter settings sees the **same** six TEST articles, exactly once.
- **Protocol qualification caveat:** `S14-ORDER.md` was committed before execution, and the source roster and operator were constructed before the run, but contrary to one sentence of that order, the literal roster/source file itself was **not Git-committed before starting TRAIN**. The fit manifest seals the roster digest before TEST, but no independently verifiable pre-TRAIN source-file hash receipt exists. This departure limits strict preregistration claims. It does **not** invalidate that the single TEST opening occurred after DEV selection, but prevents treating this as a fully independently preregistered physical trial.

## Results

| Metric | Frozen raw native | Frozen centered delta | Aligned paired adapter | Exchanged-label adapter |
|---|---:|---:|---:|---:|
| DEV reciprocal correct articles /6 | 0 | 0 | **1** on each of 3 seeds | 0 |
| TEST reciprocal correct articles /6 | **0** | **0** | **0** on all 3 seeds | **0** |
| TEST correct original source in top eight /12 | 10 | 4 | **2** on all 3 seeds | 4 |
| TEST correct original source at rank one /12 | 0 | 0 | **0** | 0 |
| TEST mean correct-source rank | 6.667 | 10.167 | 11.750 / 11.833 / 11.750 | 10.167 |
| TEST question-blind reciprocal articles /6 | Not run | Not run | **0** on all 3 seeds | **0** |

The alternate query baseline `q_pre`, which has seen only the source passage, also achieved **0/6** reciprocal articles and **8/12** top-eight correct targets at TEST. For the learned aligned arm, 2/6 A questions and 3/6 B questions individually preferred their own fact, but never on the same article. This was a repeated failure of binding, not just a lack of top-one source rank. The DEV one-article success **did not transfer**, and the aligned training moved the correct source's TEST rank *worse* compared with the unmodified native query.

The exchanged-label arm's DEV selector chose epoch zero for all three seeds. That means these entries are exact untrained delta-query baselines, not evidence of a successful learned wrong-label model. The choice is a valid negative control under the registered selection rule, but it does not test a final exchanged-training parameter if DEV vetoed all updates. Report the choice rather than implying that exchanged training was effective.

## Interpretation

The **strict reciprocal source-binding gate failed prospectively**. Subtracting the causal passage query did not isolate a consistently useful actor-to-value query direction for a diagonal/cyclic-neighbor adapter trained with this fixed pair-contrast update. On the present synthetic corpus, the frozen V4 raw query was better at locating gold in top eight than the trained centered adapter. Neither identity changes nor an offline oracle were introduced at inference, so this failure tests the actual available native question-state signal under a restricted, parameter-efficient training adapter. It does **not** establish an impossibility of geometric attention or even of a richer native query-learning objective. The source keys remain distinguishable on the previously studied historical panel (S.11); binding a question to the right key remains unresolved.

A separate future study should audit whether `q_final-q_pre` has pair-discriminative signal before choosing a learner, and should pursue **native** source-address gradient integration with train/serve/CUDA parity and fresh actor/value-disjoint rosters. It should maintain identical-source question exchange, reversed fact order, question-blind, exchanged-label and natural-context controls, then require genuinely retained original partner/EOS factual behavior before a PR or promotion. Do not retune S.14's now-open TEST.

## Reproduction and archived evidence

Rust implementation `s14/src/main.rs` (native input, quantized adapter, deterministic update order, saved custody); original input receipts and selected 128-coordinate adapter weights `s14/evidence/TRAIN-DEV-LOCK.json`; TRAIN and DEV measurements `s14/evidence/train-dev.jsonl`; one-time TEST output `s14/evidence/test.jsonl`; lock `s14/evidence/TEST-OPENED.lock`; independently checked summary `s14/evidence/SUMMARY.jsonl`.

```sh
cargo test -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s14/Cargo.toml
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/s14/analyze.py
```

Do **not** rerun the archived TEST. The training and test executables separately refuse an existing fitting manifest or TEST-opened lock. Another reproduction requires an entirely new scratch directory, and it is a repeat on a known exposed synthetic roster, not new prospective validation. No files from earlier dirty worktrees or the primary checkout were changed.
