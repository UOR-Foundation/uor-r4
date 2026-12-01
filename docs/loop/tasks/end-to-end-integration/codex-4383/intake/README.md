# SQuAD TRAIN question-swap intake

The gate verified 371 pairs of published positive questions on 86 previously studied SQuAD 2.0 TRAIN passages. Both questions in each pair have different original source starts, an exactly reproducible assistant response ID sequence at that start and no competing full-text mention detected by the checks below. Nine pairs share the same opening ID at different original locations. A read must use the question to distinguish those locations. This is a host-side annotation and tokenization result for ordinary single-turn inputs. Semantic alternate answers, reader election and writer release require separate checks. [Input census](../evidence/intake-freeze.json) · [Grading census](../evidence/intake-grade.json)

| Partition | Original article components | Passages | Natural question IDs | Frozen pairs with different text | Supported pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Fit | 18 | 93 | 758 | 2,818 | 371 |
| Internal reserve | 7 | 37 | 304 | 1,145 | Sealed before grading |
| Total | 25 | 130 | 1,062 | 3,963 | |

One additional unordered ID pair repeated identical question text and was excluded before the freeze. The fit includes 326 published positives and 432 published impossible questions. The grader rejected 2,447 fit pairs. The reasons overlap. They include 2,344 pairs with a published impossible question, 139 with a competing normalized mention, 138 with a competing exact-text mention, 119 with a rival full reply ID sequence, 81 with a contextual leading-space mismatch and 14 with the same annotated original start. The receipt includes every counted reason and separates question and pair denominators. [Grading census](../evidence/intake-grade.json)

## Selection and custody

The freeze first authenticates the author-published TRAIN bytes, the 260 TRAIN roster entries from #4329, the case identities in the #4330 TRAIN fit and the production tokenizer. It requires all 130 exact article and zero-based paragraph identities, joins every paragraph by digest and verifies both roster question identities and verbatim text. It then takes every upstream question on each authorized paragraph and forms all unordered pairs of different verbatim questions. Annotation fields stay opaque in this pass. Historical annotation-review flags appear only in the fit grade. The internal reserve question texts and pairs are frozen before grading. Its annotations, official DEV, the former article reserve and the 26-pair reserve remain sealed. [Prior TRAIN supply](../../../written-state-count-model/codex-4329/supply/README.md) · [Publisher attribution](../../../written-state-count-model/codex-4329/archive/ATTRIBUTION.md)

Connected components join normalized article title, exact or normalized passage identity and normalized question text. Normalization uses lowercase Unicode alphanumeric words separated by spaces. A component's SHA-256 binds a fixed salt and its sorted original article/paragraph keys. In ascending digest order, each component with zero-based rank divisible by four goes to the internal reserve. The split declares independence only within this projection. Eighty earlier fit passages and 160 exact earlier fit questions occur in the new fit. Thirty-four earlier fit passages and 68 exact earlier fit questions occur in the internal reserve. The 371 eligible pairs include 159 pairs with one exact question from the earlier fit and 212 pairs with neither exact question in that fit. Prior corpus and artifact exposure remains unresolved. [Input census](../evidence/intake-freeze.json) · [Grading census](../evidence/intake-grade.json)

The ordinary prompt is one user message with the verbatim paragraph, one separating space and the verbatim human question. Protocol 2 encodes the assistant opening. Every content token contributes its role, turn, absolute prefix index, original ID and original and serialized byte intervals. Question tokens and repeated IDs remain among the candidates. The prefix checksum hashes zero-based prefix IDs as consecutive little-endian 16-bit words. Each row also records the start of the last 192 IDs independently of the untruncated candidate inventory.

## Grading and source coordinates

The independent grade invocation reproduces every freeze member from the pinned inputs and compares the bytes and receipt before opening fit annotations. The grade requires a single exact positive span at the original Unicode scalar offset. Its byte interval must match the original paragraph and encode to the exact canonical reply content, including its leading space and leaving EOS out of the source interval. The absolute, half-open `copy_tokens` interval starts at the token that would be copied at the assistant opening. The `lexical_tokens` interval excludes any separate leading space token. The grade checks that the copy start is inside the last 192 prefix IDs.

Distinct full ranges and starts are tracked independently. A pair with the same annotated byte start or the same direct copy token start is rejected. A repeated full answer ID sequence, repeated exact text or competing case- and punctuation-normalized full answer mention anywhere in the user turn also rejects the row. Repeated opening IDs alone are retained. Seven supported pairs share the first lexical ID. Four have overlapping annotated byte intervals with different starts. The grade uses dataset annotations and mechanical mention checks. The historical spot check found errors in published impossible labels. Their exact distractors and known flags remain available as provenance and supply no abstention supervision here. [Historical label review](../../../written-state-count-model/codex-4329/evidence/label-review.md)

Private Wick members include the following files.

| Member | Contents |
| --- | --- |
| `freeze/{fit,internal-reserve}-inputs.jsonl` | Case ID, raw role messages, original passage and question identity, prefix IDs and digests, and all ordinary user content occurrences before grading |
| `freeze/{fit,internal-reserve}-pairs.jsonl` | Pair ID, lexicographically sorted case IDs, component and partition before grading |
| `grade/questions.jsonl` | Per-question annotated text and ranges, exact copy range, opening rivals, exposure flags and rejection reasons |
| `grade/pairs.jsonl` | Every frozen fit pair, acceptance, both sides' rejection reasons and address strata |
| `grade/fit-rows.jsonl` | The accepted subset of the pair grade, ordered by article, paragraph and case IDs |
| `grade/ordinary-messages.jsonl` | One row per accepted question ID, containing only `case_id` and ordinary role `messages` |

The ground truth and pair memberships are carried by separate files. A fit can hash-sort the accepted pairs by ID and greedily choose each pair whose case IDs have not appeared earlier. A Wick replay with the separate fit preparation command obtained 123 case-disjoint pairs and rechecked both original source slices against both ordinary prefixes.

## Reproduce on Wick

Use this source directory with the checked-in tokenizer crate and the existing Wick inputs. Supply fresh absolute paths for `output` and `target`.

```sh
umask 077
runs=/mnt/plexpool/uor-r4-corpus/runs
cargo test --locked --offline --manifest-path "$intake/Cargo.toml" --target-dir "$target"
cargo build --locked --offline --release --manifest-path "$intake/Cargo.toml" --target-dir "$target"
tool="$target/release/question-source-intake"
mkdir "$output"
"$tool" freeze "$runs" "$output/freeze"
chmod a-w "$output/freeze" "$output/freeze/"*
"$tool" grade-fit "$runs" "$output/freeze" "$output/grade"
chmod a-w "$output/grade" "$output/grade/"*
bash "$intake/check-seal.sh" "$tool" "$runs" "$output/freeze" "$output/controls"
```

The version 3 result is under `/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-native-question-source-intake-v3` on Wick. It reproduced every version 2 freeze and grade member byte for byte. The version 2 control run stopped at the changed receipt before reaching the changed member. The final verifier checks each member first. It refused a changed source position with the same token ID, a missing pair and a partition change, each with a resealed member digest. Five finite Rust tests checked Unicode offsets, repeated text, normalized mention detection, label opacity and transitive component grouping. No model or GPU ran. [Corruption checks](../evidence/intake-controls.tsv) · [Rust tests](../evidence/intake-tests.txt)
