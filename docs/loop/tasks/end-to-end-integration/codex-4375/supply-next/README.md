# QuAC TRAIN supply for the next release fit

The complete official QuAC v0.2 TRAIN scan found **870 continuing rows and 15,057 terminal rows** that pass the strict native source and role screens and fit within 4,096 IDs including EOS. Requiring at least one genuinely earlier source-anchored, non-abstention answer leaves **806 continuing rows and 13,724 terminal rows**. Requiring the full prior and current question history to have no normalized question collision with excluded articles further leaves **410 continuing rows and 6,980 terminal rows**.

| Screen | Action | Rows | Records | Normalized articles | Question families | Exact source occurrences |
|---|---|---:|---:|---:|---:|---:|
| ≤4,096 IDs | Terminal | 15,057 | 7,305 | 2,581 | 12,386 | 14,827 |
| ≤4,096 IDs | Continuing | 870 | 776 | 624 | 793 | 865 |
| ≤4,096 IDs, previous original dialogue | Terminal | 13,855 | 7,007 | 2,544 | 11,288 | 13,661 |
| ≤4,096 IDs, previous original dialogue | Continuing | 812 | 729 | 591 | 737 | 808 |
| ≤4,096 IDs, earlier anchored non-abstention | Terminal | 13,724 | 6,945 | 2,540 | 11,180 | 13,531 |
| ≤4,096 IDs, earlier anchored non-abstention | Continuing | 806 | 723 | 585 | 732 | 802 |
| ≤4,096 IDs, earlier anchored non-abstention and known wording exclusions | Terminal | 6,980 | 4,042 | 2,053 | 6,824 | 6,905 |
| ≤4,096 IDs, earlier anchored non-abstention and known wording exclusions | Continuing | 410 | 376 | 335 | 409 | 409 |
| ≤1,088 IDs, earlier anchored non-abstention | Terminal | 1,471 | 1,163 | 778 | 1,317 | 1,462 |
| ≤1,088 IDs, earlier anchored non-abstention | Continuing | 67 | 66 | 61 | 61 | 67 |

Question families are normalized exact literal target questions. The [aggregate](aggregate.json) also reports normalized released-sentence families, connected source components, first turns and uncapped counts. Each exact occurrence is keyed by original record, annotated start and first-sentence exclusive end. Ten occurrences support both actions within the 4,096-ID screen. Excluding all ten gives **15,047 terminal-only rows across 14,817 occurrences** and **860 continuing-only rows across 855 occurrences**. The two action populations share 638 records and 612 source components. These are inventory upper bounds for a later constrained selection. The scan makes no assignment between train and transfer partitions and does not establish disjoint volumes within those bounds.

## Corpus and release boundary

The scan reads all 11,567 official TRAIN dialogue records and 83,568 turns. It excludes 1,054 records and 7,490 turns by transitive source component. Blocked inputs are the named prior #4371 acceptance dialogue IDs, original IDs and article titles from the prior QuAC TRAIN reservation, and the six current #4375 source records across fit and TRAIN-derived reservation. Components join normalized article titles or normalized entire section bodies. An optional screen excludes all normalized target or historical questions found anywhere in the blocked TRAIN components. The official validation file and sealed historical held pairs are outside this scan, and a future blind split requires the custodian's disjointness check. The inventory does not establish absence from unnamed earlier training streams.

The tool validates each current original answer at its QuAC Unicode scalar offset converted to the exact byte interval in the original section, ignoring the trailing abstention sentinel. It requires the sentence to start the section or follow punctuation, an uppercase ASCII initial, at least 15 characters before the first period, and no earlier sentence punctuation or newline. A continuation starts with a single literal space and an uppercase ASCII letter after that period and ends in punctuation. That conservative heuristic can miss abbreviations, initials, decimal periods, quoted boundaries and non-ASCII starts. An abbreviation or false preceding punctuation can also pass; punctuation screening is a candidate bound, and grammatical review remains necessary before a fit roster is sealed. Labels come from the annotated answer extent. They encode human continuation evidence without asserting that the question explicitly asked to stop or continue.

After the text screen, the tool checks byte-level tokenization of the original first user source, the exact BPE token boundary at the annotation and the direct answer-token slice inside the actual native role prefix. The released IDs must be the answer's exact prefix. EOS is the terminal label and the next original content ID is the continuing label. Every role history preserves the original previous turns, including earlier abstentions, and rejects non-abstention historical answers that fail their own exact source check. The earlier-anchored subset requires at least one previous non-abstention span with an exact source offset.

## Reproduce on Wick

Run in a fresh private directory from the unit root so the reusable #4375 census and `supply-next/census.rs` retain their relative paths. The dependency cache was built with the system Rust compiler, currently Rust 1.93.1 for this cache.

```sh
umask 077
R=/mnt/plexpool/uor-r4-corpus/runs
P="$R/20261128-codex-grounded-margin/pairs/quac-train"
D="$P/gate/graph-first/target/release/deps"
C="$R/20261128-codex-4375-census.4cNcNWJR"
/usr/bin/rustc --edition 2024 -O -L "dependency=$D" \
  --extern "serde_json=$(ls "$D"/libserde_json-*.rlib)" \
  --extern "sha2=$(ls "$D"/libsha2-*.rlib)" \
  --extern "uor_r4_tokenizer=$(ls "$D"/libuor_r4_tokenizer-*.rlib)" \
  supply-next/census.rs -o "$NEW_PRIVATE_DIR/census"
"$NEW_PRIVATE_DIR/census" "$P/train_v0.2.json" \
  "$R/20261128-codex-grounded-reset/inputs/tokenizer.json" \
  "$R/20261128-codex-v3-source-train.8ZFNo31n/acceptance.jsonl" \
  "$P/gate/graph-first/reserved/train-pairs.jsonl" \
  "$C/train.jsonl" "$C/provisional-reserved.jsonl" > "$NEW_PRIVATE_DIR/aggregate.json"
sha256sum "$NEW_PRIVATE_DIR/aggregate.json"
```

The pinned aggregate hash is `e0cd1136f71592d052012e49b08bf8871efcb0f772fbad1ce47508fe5ec5fba0`. Its compiler and dependency paths use the prior TRAIN inventory. The scan exports only aggregate counts and input hashes and used no model or GPU execution.
