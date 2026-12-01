# Natural release-action data

The Wick packet contains 24 fit pairs and 12 reserved pairs from official QuAC v0.2 TRAIN. Each pair has one terminal and one continuing turn, from different original source components, with the same BPE counts for the current question and the copied first sentence. All 72 rows use the original first-user article section and every preceding dialogue turn in original order. The deepest chosen turn is 8. The first-span oracle supplies an exact, direct original token interval. Both labels have an ordinary next ID inside the same first-user passage after the copied period. Every continuing reference begins its second sentence with that exact source ID. Terminal reference IDs end at the period followed by EOS.

| Partition | Stop | Continue | Exact question and copy length pairs | Full prefix IDs | Complete document IDs including EOS |
|---|---:|---:|---:|---:|---:|
| Fit | 24 | 24 | 24 | 889–1,819 | 921–1,861 |
| Reserve from public TRAIN | 12 | 12 | 12 | 971–1,663 | 997–1,712 |

Question lengths span 6–18 BPE IDs, and matched-pair prompt lengths differ by 2–73 IDs. The selection has 72 distinct source components, dialogue IDs, turn IDs, normalized current questions, normalized released sentences and normalized full answers. Strict upstream exclusions block transitive overlap by normalized article or section body with the six prior #4375 source records, any earlier #4371 acceptance record and the earlier TRAIN reservation. They also block any collision of a current or historical question with blocked-component TRAIN wording. The new materializer additionally excludes exact normalized released sentences and full answers from all six prior stop/continue pairs. It reads no official validation or sealed historical held files. The reserve is derived from public TRAIN and its boundaries were inspected before scoring. QuAC annotations provide the terminal/continuing targets implicitly through answer extent. The set does not measure explicit synthetic stop/continue instructions or prove disjointness from unnamed prior training data.

## Selection and address controls

The [gate](gate.json) starts with all 6,980 terminal and 410 continuing rows of the stricter prior inventory. The new direct successor and known wording checks retain 5,199 terminal and 402 continuing rows. The checker requires a same-passage successor immediately after a standalone period ID, a byte-exact first-user opening, an uppercase start to the following sentence, and exact successor agreement with any continuing reference. It searches for a separate occurrence of the identical successor ID outside the supplied first span and its true successor, in the original section body. This search has no effect on selection.

The matcher builds edges only between opposite labels of equal current-question BPE length and different normalized wording and source components. Edge rank is lexicographic by absolute difference in released BPE length, genuine history count, full prefix length and first-user content length, then by stable official corpus scan order. The greedy sweep inserts each row once and excludes any already-used source component, dialogue ID, turn ID or normalized wording in the same field. The first 36 edges supply the packet. Every third edge is reserved to spread matching ranks across partitions.

A manual boundary pass reviewed the first sentence, its surrounding passage and the full reference before any model execution. It rejected nine continuing candidates across successive rosters. Six cut abbreviations or initials at the first period and three included an open or partial quotation. The final candidates were then re-read. The private rejection file keys these judgments by turn SHA-256, so the deterministic matcher can reproduce the final packet. The 287 greedy disjoint pairs in the resulting census describe available supply under this matching order. The manual finding covers the selected roster and inspected replacements.

| Partition | Same-ID wrong address, stop | Same-ID wrong address, continue | Both addresses matched within pair |
|---|---:|---:|---:|
| Fit | 15/24 | 19/24 | 14/24 |
| Reserve | 7/12 | 8/12 | 6/12 |

The authenticated first-span claim stays fixed for the wrong-address arm. The alternate release successor carries its own valid pin for a different absolute prompt index containing the identical successor ID. This arrangement tests whether the client verifies the offered address against the original span, despite its matching token. Rows with no matching alternate have a null fixture. Their wrong-address arm has no eligible same-ID control.

## Custody and replay

The sealed directory is `/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4376-action-data.XfO8stsp/sealed` on Wick. It contains 200 files totaling 1,483,487 logical bytes. `cases/cases.jsonl` is 760,997 bytes and `cases/pairs.jsonl` is 372,765 bytes. Each numbered case contains `messages.json` and `true.json`. The 49 eligible cases also contain `wrong-successor.json`. Case splits are `train` and `reserved_from_public_train`. Source successor arguments come from `source_successor_index` and `source_successor_pin` for the true address, or `wrong_occurrence.absolute_index` and `wrong_occurrence.pin` for the decoy. Both pin formats use initial assistant-prefix IDs serialized as little-endian u16.

| Member | SHA-256 |
|---|---|
| `gate.json` | `8c5939fea69373fe589e7f4cb116af8570859480fec4f5067caecc9e12e3be8a` |
| `members.sha256` | `a5c45c06c632964180d497c2f10be502ed98d867657300c7b58265d2eb942c09` |
| `cases/members.sha256` | `f999791f82a8251a541e8068694b8f85bd0988993fd2f1324813c0a3d27d8011` |
| `cases/cases.jsonl` | `6c452b092e7778d467ace08dd8df895ceec6406261cd57bf66ac338e8e66f5cf` |
| `cases/pairs.jsonl` | `06924f5bb8e769c6908bac83753910d4116cd3d28bf598dbb62d5edca8404948` |

Keep the unit directory next to its original #4375 sources on Wick. The driver verifies both historical source files before adding the candidate hook to a private build copy. It checks all six private inputs against their pinned digests. GNU coreutils and patch, the system Rust compiler with the existing tokenizer dependency cache, jq and Perl are used for build and independent readback.

```bash
data=docs/loop/tasks/end-to-end-integration/codex-4376/data
base=/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4376-action-data.XfO8stsp
verified="$base/sealed"
new="$base/replay-fresh"
"$data/run-wick.sh" "$verified/review-exclusions.json" "$new"
"$data/verify-wick.sh" "$new"
diff -qr "$verified" "$new"
```

The two Wick materializations compared byte for byte. The independent readback checks the direct original prompt interval, source successor and reference identities, message/authentication pins, split balance, distinct source components and same-ID decoy addresses. No model or GPU execution was used for materialization.
