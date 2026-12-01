# Natural source-credit matches in the opened 4411 articles

The pinned SQuAD TRAIN article subset contains **seven authentic same-passage question pairs** satisfying the source-credit token constraints. Each pair supports two mechanically qualified single-year edit directions, one per source span. No independent editorial determinacy result is included in this census. The census runs no model and authorizes no fitting or evaluation.

| Stage | Count |
| --- | ---: |
| Released article identities | 24 |
| Source paragraphs in those articles | 1,294 |
| Authentic source questions in those paragraphs | 8,690 |
| Questions with a qualifying original annotated span | 5,500 |
| Same-paragraph source-span pairs before distinctness and edit filters | 11,774 |
| Proposed same-decade single-digit edit directions | 2,259 |
| Directions that survive the existing 4411 literal and token checks | 1,832 |
| Strictly matched directions | **14** |
| Underlying question pairs, distinct passages, distinct opened articles | **7, 6, 5** |

## Eligibility and measurement

The released tape supplies the exact article-title whitelist. The Wick script authenticates the source archive, released tape, and tokenizer before projecting only those 24 articles. The executable checks exact whitelist equality and recovers the sealed released paragraph and both authentic source questions in every article. The source archive checksum covers the upstream SQuAD TRAIN file. The census inspects question and passage content only within the whitelist and has no holdout or new-roster input.

The Rust executable reuses [the original 4411 qualification functions](../../supply/src/main.rs) and the ordinary literal-roles v2 encoder. The original two questions are human-authored and remain verbatim. Each question needs an agreed, exact, uniquely located original answer annotation on a disjoint span. The answer cannot be echoed in either question. A directional edit uses the original supply term's first eligible neighbor year within the same decade. It changes one digit, preserves source character width, and excludes obvious ranges and a replacement already present in the passage or questions. Existing qualification checks that the serialized edit changes IDs only within the edited fact's span and that the untouched response is identical.

For each edit direction the four histories must have:

- The same ordinary prompt length. The question fixture also verifies identical lengths of the actual serialized question suffix, starting at the passage separator, with no token straddling that boundary.
- The same teacher-forced response length, including EOS, and therefore the same absolute EOS supervision index.
- The same absolute source-ID positions across the four histories and four IDs at each span. Which of the equally wide source spans is asked about reverses with the question.

All fourteen directions have six target IDs including EOS. Equal serialized question lengths are 11 IDs for three pairs, 16 for two, and 17 and 28 for one pair each. Pairwise separation between the first source IDs ranges from 18 to 169. Equal timing and width control exposure geometry. Actual lexical continuation targets still differ.

The mechanical oracle follows the pinned source annotations and prescribed one-digit substitutions. Independent reading must establish that both authentic questions have determinate answers on all three passage variants, that each edit changes exactly the intended answer, and that the remaining answer still follows from its source. No directional merits, ballot results or passage semantics are inferred from token matching.

## Overlap and support

Twelve directions from six pairs use other passages in the opened articles, with zero exact or normalized question overlap against the released questions. The other two directions share one released passage and one released question, both by source ID and by normalized text. The seven candidate pairs contain 13 distinct source IDs and 12 question texts under the Rust supply normalization. Among 21 cross-pair comparisons, three share an article, one shares an exact passage, one shares a source question ID, and one shares a question under the independent ASCII-normalized audit. The five-article support places an upper bound of five pairs if an eventual design requires one pair per distinct article. Each pair contributes two mirrored edit directions, so the fourteen directions are dependent.

## Reproduction and custody

Stage this directory, the sibling `supply/src/main.rs`, and `crates/uor-r4-tokenizer/` on Wick preserving repository-relative paths. Run from the staged tree with the local Cargo cache:

```sh
./run-wick.sh /mnt/plexpool/uor-r4-corpus/runs/NEW-NATURAL-CREDIT-CENSUS
```

The script requires a fresh output directory and uses private files. The verified v4 member manifest is `/mnt/plexpool/uor-r4-corpus/runs/codex-4411-natural-credit.nbwttXcj/run-v4/members.sha256`, SHA-256 `c9e4029d7482c2a2da1a6e5f18954d68b58c9f1bf4a08a2b19f2483b04798877`. [aggregate.json](aggregate.json) contains the authenticated input pins and the full table of matching conditions. [overlap.json](overlap.json) is reproduced with `jq -s -f check-overlap.jq "$output/census/private-candidates.jsonl"`. The candidate tape is byte-identical across the v3 and v4 Wick runs. Replaying v4 and reading back the member manifest verify reproducibility. A negative test changes one projected title to a synthetic unauthorized title and checks that the executable rejects the projection before creating output.

The Wick-only read-only packets are in the same run root. Their manifest checks pass. They contain seven rows each.

- `blind-review-v1/questions.jsonl` is the review view, SHA-256 `2b1a0ec82117cf49f5ac7e8535490908b804645a239f922fce01c51708e5a66f`. It contains the original passage, passage variants A/B ordered by opaque edit-group hash, and questions A/B. The first nibble of the opaque pair ID determines question order. Nibbles 0–7 retain source position order, 8–f reverse it. The view supplies only the opaque pair ID and text. Reproduce it with `jq -sc -f blind-review.jq "$output/census/private-candidates.jsonl"`.
- `oracle-v1/answers.jsonl` is the separate reconciliation view, SHA-256 `ba791e6a1b73ffba4251cabbc4d9c5dcc9205bfb716f97ceea1710c2c361e865`. It keys answers by the same opaque `pair_id`, then by `passage_original`, `passage_a`, `passage_b`, and `question_a`, `question_b` within each. The renderer verifies exact passage ordering and joins each displayed question by its exact text. Reproduce it with `jq -sc --slurpfile blind "$blind" -f oracle.jq "$output/census/private-candidates.jsonl"`. Keep this view in custody until independent ballots are sealed.

## [codex] Independent editorial outcome

[codex] Two independent agent readers received the seven original passages, their two edited versions and both questions, with no answer keys or source annotations. Before comparing their ballots with the stored reference, we required both readers to recover every target exactly and independently judge all three versions determinate. Both reproduced all 42 reference answers. One accepted four pairs and the other accepted two. Their intersection contains two pairs from different articles, four distinct questions and four possible single-fact edits. The other five pairs include questions that infer an unstated end, first revision, composition date or return to power from a related dated event. Agreement on the likely year alone would have admitted all five. These were agent editorial judgments, separate from human chat ratings. [Editorial aggregate](editorial.json)

[codex] The two accepted passages have 207 and 294 original IDs through the opening. Each source spans four original IDs; each full answer takes six including EOS. The source starts are 109 and 71 tokens apart respectively. Both source spans in each passage precede the final 64 tokens. Neither accepted passage nor any of its questions duplicates the released 4411 TRAIN prompts, although both articles were already open. Counting each original passage once gives 12 distinct passage–question histories across two articles. These supply a small experiment on source-specific training credit, with both absolute timing and source position matched. Their size, year-only answer class and opened article provenance limit any generalization claim. No checkpoint has run on these histories.

[codex] The two ballots are retained only in the private Wick research root as `reader-a/answers.json` and `reader-b/answers.json`. From that root, regrade with `jq -n --slurpfile oracle oracle-v1/answers.jsonl --slurpfile candidates run-v4/census/private-candidates.jsonl --slurpfile a reader-a/answers.json --slurpfile b reader-b/answers.json -f reconcile-readers-v2/reconcile-readers.jq`. The readback refuses duplicate pair IDs. Planting wrong answer text or vetoing every case produces zero eligible pairs. The six-member readback manifest SHA-256 is `1657a86ac06e25f6394c198c7045121ce5295e00371c6643069be2dcfdafa2e3`.
