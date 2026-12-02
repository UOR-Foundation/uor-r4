# NCQ-001R: Prospective multi-token causal source-address acquisition

**Status: PASS_BOUNDED_MULTITOKEN_ACQUISITION / FAIL_RETAINED_FACTS / NOT_GPU_QUALIFIED / NO_PROMOTION**

Executed 2026-12-01 on the owner's ARM64 Mac using Remote Desktop Commander. Work occurred in the existing isolated `~/uor-r4-ncq-006b` research checkout, pinned base `e6b4cab2c3a079368466d0499a919d96900ea7fb`. Canonical GitHub destination: `UOR-Foundation/uor-r4`. Source checkpoint and clean `~/uor-r4` main checkout were preserved.

## Negative controls and decision FIRST

**Neither learned seed is acceptable for integration into the retained model.** Both learn to extend novel multi-token source values, but they also damage previously correct single-token Gate0c facts. These losses violate the stated retention gate. No new checkpoint, production flag, model promotion, GPU training or architectural change is authorized by these data.

| Complete self-fed evaluation | Frozen, zero-weight control | Integer seed 2026120101 | Integer seed 2026120102 |
|---|---:|---:|---:|
| New value-disjoint composite test exact facts /412 | **0** | **223** | **370** |
| New composite test partner replies /412 | **412** | 412 | 412 |
| New composite test natural EOS /824 | 823 | 823 | **824** |
| Historical Gate0c B exact facts /64 | **59** | **44** | **9** |
| Gate0c B partner replies /64 | **64** | 64 | 64 |
| Gate0c B natural EOS /128 | 128 | 128 | 128 |
| Gate0d M novel-word exact facts /64 | 0 | **10** | **37** |
| Gate0d M partner replies /64 | 64 | 64 | 64 |
| Gate0d W multiword exact facts /64 | 0 | 0 | **2** |
| Gate0d W partner replies /64 | 64 | 64 | 64 |

Seed 1 repairs three historical B fact replies (docs 16, 17, 48), but loses 18 previously correct B replies, yielding 44/64. Seed 2 repairs the same three but loses **53** previously correct B replies, yielding 9/64. Both retain all Gate0c B partner replies and natural EOS. They also retain 412/412 partner replies on the prospective composite population.

At least **370/412 = 89.81%** exact prospective composite fact replies and **37/64 = 57.81%** exact M novel-word replies are produced by the stronger native self-fed experimental arm, *not* a forced expected-token evaluator. However the generated value must occur in the supplied source, and the tested prose templates remain familiar. These are controlled source-copy tasks, not evidence of open-domain or frontier language competence.

### Qualification conclusion

- **Acquisition in a bounded task: YES**, with new exact complete-value successes in both shuffled training orders and original model frozen.
- **Stable / safe retention: NO**, dramatically violated by both trained orders.
- **Multiword transfer: weak**, 0/64 W for seed 1 and 2/64 for seed 2.
- **General prose or unrestricted dialogue: NOT DEMONSTRATED.**
- **Full native train/serve or GPU parity for this new overlay: NOT QUALIFIED.** The feature is an isolated D84 CPU diagnostic, not a model checkpoint or runtime production path.

## Causal mechanism actually exercised

The earlier NCQ-001Q diagnostic trained a 9-feature continuation classifier and maintained a separate causal state, but did not use its full state transition in held-out grading or serving. This unit introduces the separately gated `ncq001r.rs` module in the native Butterfly V4 Rust binary and integrates its inference-observable features and its state transition into **both** teacher-forced evaluation and a real self-fed experimental decoder.

For each reply, let the state be:

`O_t = (source_step, source_token, active, age)`.

The integer learner outputs four actions: ordinary language/frame, source onset, continue, and terminate. **Five offline label roles** are supervised distinctly: first-turn frame, source onset, interior subword, post-value termination, partner text, and partner EOS (the last two are independent negative/control phases). All labels are training/evaluation-only.

The state stores the **exact native KV source occurrence address**, not the identity of an expected answer word. On a predicted onset it binds a live positive native sparse read from the current prompt. On predicted continuation, it checks the previously emitted token against the stored source token and advances to the next exact token in the already observed source passage, even if a later geometric KV read has drifted to a different address. On a predicted termination, invalid causal transition or ordinary frame, it clears state. The code never uses a ground-truth value span, expected continuation token, or hard-coded answer template at inference.

Feature computation for training and experimental serving uses the same Rust `snapshot` helper: actual native sparse source address/mass, live native next-token prediction, token equality and causal read movement, copy-gate mass, source-token uniqueness, relative position, and the current obligation state's active/eligible/age fields. Teacher-forced state training uses labeled prior decisions; self-fed inference uses only the learner's previous predictions. This difference is explicit and measured, not collapsed into the teacher-forced confusion matrix.

The learner uses a bounded **4-class signed-integer mistake update**, with no softmax, dense matrix multiply, additional transformer or floating-point runtime.

## Predetermined independent training/validation/test exposures

The entire original Gate0c Pool A contains 1,652 distinct original source values, confirmed by a native JSON source audit (1,652/1,652 unique). The deterministic ordered source-row partition is `index mod 8`: first four residues for training, next two for validation, last two for prospective test. Each partition composes only its own source words; training composition salt 37, validation salt 43 and test salt 53. Full composite values have zero exact overlap across all three splits; because original values are unique and used in disjoint partitions, source component words are also disjoint across the partitions. Original Gate0c Pool B and Gate0d M/W are excluded from every learner update.

| Split | Composite conversations | Values with 2+ ByteBPE tokens | Interior continuation supervision |
|---|---:|---:|---:|
| Training | 828 | 828 | **1,470** |
| Validation | 412 | 412 | **755** |
| Prospective internal test | 412 | 412 | **762** |

The split sizes and token-count histograms were logged **before** fitting. The test contains familiar source and reply templates with **novel complete values and disjoint constituent original words**; this is a value-composition transfer test, not a prose-held-out generalization test. The additional Gate0d M/W evaluation populations were previously inspected in the research program, though they were never used to train or choose either NCQ-001R integer seed; do not call them entirely untouched program-level benchmarks.

Two predetermined, independent LCG/Fisher-Yates training permutations, seeds `2026120101` and `2026120102`, each trained a fresh zero-initialized integer learner for one pass over both fact and partner-turn supervision. The source checkpoint and native trunk/heads are not updated. These are two **order seeds**, not independently initialized model checkpoints. Both produce nonzero exact native source continuation behavior.

## Teacher-forced phase results, for mechanism diagnosis only

| Prospective internal test position | Seed 1 correct action | Seed 2 correct action |
|---|---:|---:|
| Source onset | 411/412 | 411/412 |
| Interior value continuation | **431/762** | **713/762** |
| Post-value termination | 821/824 | 131/824 |
| Legal contiguous source-address transitions executed | 432 | 993 |
| Noncontiguous transitions admitted | 0 | 0 |

The weak termination classification of seed 2 is mechanistically consistent with its severe original Gate0c regression; this is a **hypothesis** about causal responsibility, not a proven explanation. The model still produces natural EOS on the measured complete replies because token EOS remains under native election rather than being forcibly emitted by the classifier. Partner text is supervised as a separate negative class, and partner EOS as a separate termination class. Their teacher-forced mistakes are preserved in raw confusion matrices.

**Do not substitute these teacher-forced results for self-fed accuracy.** Source addresses and emission paths are allowed to diverge during generation; only the complete self-fed panel above tests actual learned overrides.

## Direct serving-control and native verification

The experimental decoder's zero-weight `Unit::default()` made exactly **zero** token overrides. On the full Gate0c B panel it produced the same **59 historical successful document indices** as the original retained replay, not merely the same total count. On B it reproduced 59/64 facts, 64/64 partner replies and 128/128 natural EOS; on M and W it reproduced 0/64 facts and 64/64 partners in each. On the independent composite test the original had 0/412 exact facts, 412/412 partners and 823/824 natural EOS.

The final default, unmodified binary path was rerun on first two B conversations and reproduced their original serialized conversation objects **exactly**, 2/2 facts, 2/2 partners, 4/4 EOS. This is a bounded default-path parity check, **not full GPU/reference parity of the new learned copy overlay**.

- Dedicated `ncq001r` Rust unit tests: **2/2 PASS** (causal source-address advance/reset and integer loss update).
- Full `cargo test --offline -p uor-r4-native-vector --lib`: **128/128 PASS**.
- Native release `butterfly-v4` build: PASS.
- `git diff --check`: PASS.
- Original checkpoint SHA-256 reverified unchanged; `~/uor-r4` main checkout clean.
- NCQ-001Q PR #4383 was checked live during this unit: **open, not merged**, head `e3661323ca9cf74e7fad73aa5d8a0a8b01ab0d23`. Do not assume its previous exact-head review qualifies any new commit.

No GPU time, model promotion, new trained checkpoint save or production flag was used.

### Evidence integrity

Mac artifacts under `~/uor-r4-ncq-inputs/`:

- Prospective two-seed complete native research transcript `ncq001r-prospective-B2.stderr`, SHA-256 `7588a3778c2fb6cb104341a196037d59f398eca3e91186622ee04d1bb116b13e` (the `--limit 2` applies only to ordinary Gate0c output after the separately gated full training/validation/test and B/M/W controls).
- Ordinary replay output `ncq001r-prospective-B2.json`, SHA-256 `856151a82ef56065f1d17f5255d052b45cfb21e7b2f5d637bb60634d24367da6`.
- Final default-path first-two-B parity `ncq001r-final-baseline-B2.json`, SHA-256 `e86265f93e60e2ef0a87982e2701a25bc0fa1a6c9b7416661ca91532cc4ac7c0`.
- Isolated new Rust module `ncq001r.rs`, SHA-256 `ccdbc7d285021d46d42a7b0c1523c7d35a9c0a23b20839c5bf0e65eacaf23451` after a semantic-preserving removal of an unnecessary `expect` and final recompilation. The full five-file pre-existing NCQ tracked diff has SHA-256 `fb4ece71c711555e89313f9cfbd3cc7c5e4adb4ee8780793439355be9d777c8a`, and includes prior uncommitted NCQ experiments, **not** a standalone code patch.
- Logs `/tmp/ncq001r-final-unit.log`, `/tmp/ncq001r-final-native-vector.log`, `/tmp/ncq001r-final-build.log`. The long run was CPU-only on the Mac.
- Frozen checkpoint SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; tokenizer `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`; original Pool A/B corpus `e294e630e655c69be32b6bf094255550651f25fbbdfde3e47abee20bec7f5e5d`.

## Decision and next research handoff

**Keep the learned exact source-address continuation concept for research; reject both tested trained modes for production.** The previously unqualified causal state now demonstrably produces nonzero, independently partitioned novel-value complete replies through actual native self-fed emission, including successes on an external novel-word panel. But learned continuation is over-applied and causes serious forgetting. The next experiment should isolate the **end-of-value/release obligation** and provide explicit balanced training signals for short single-token values, interior subwords and source-to-frame transitions without querying target labels at inference. Pre-register retention as a hard gate, train and select using only new prospective train/validation populations, then evaluate on a fresh held-out test; do not fit against the already repeatedly inspected Gate0c B/M/W panels.

An admissible future candidate must preserve all 59 already-correct B replies (not only the aggregate count), all partner/EOS controls, and beat the frozen model on independently held-out multi-token values in **both** training-order seeds before D94 GPU qualification can be proposed. Respect no-matmul, native integer operations, typed source identity, checkpoint artifact determinism and protected GitHub review.

This is an implemented and executed *research experiment*, not a claim that R4 is a finished language model.

[executed on device: Caseys-MacBook-Pro.local (fb5bd4fc-de68-4f75-b674-a7b5a24eef94)]