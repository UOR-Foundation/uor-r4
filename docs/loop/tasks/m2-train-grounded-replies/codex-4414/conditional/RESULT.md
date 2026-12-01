# [codex] The supplied answer prefix distinguishes two questions by itself

[codex] A separate [FIT](FIT.json) approved replay of the [supplied-prefix probe](GO.json) through the ordinary D11 transition. The host reopened the frozen P4 artifact and actual saved heads. On each of 12 TRAIN boundaries per endpoint it independently ranked all 4,095 eligible original IDs and checked both nominated candidates and the committed winner against CUDA. All [72 observations matched](parity.json). This step supplied the first four response IDs. No ordinary-completion credit comes from this result.

| Endpoint | Both edited assignments prefer their own digit / 4 | Own digit wins the full vocabulary on both / 4 | Both questions correct when passage and supplied prefix are identical / 3 |
|---|---:|---:|---:|
| Frozen | 4 | 3 | 0 |
| Zero attachment | 4 | 3 | 0 |
| Geometry 441400 | 3 | 3 | 1 |
| Ordered 441400 | 4 | 2 | 1 |
| Geometry 441401 | 4 | 2 | 0 |
| Ordered 441401 | 4 | 2 | 1 |

[codex] In the first article, one question supplies the prefix ` 189` and the other ` 190`. A model seeing those prefixes can distinguish the two without reading the questions. In the second article, both questions supply ` 185`. For each of its three passage versions the requested digits differ across the two questions. The frozen model chose the **same digit on both questions in all three versions**. On the original passage it chose 7 for both, where the first question required 3 and the second required 7. Editing the first fact from 1853 to 1854 left both winners at 7. Editing the other fact from 1857 to 1858 changed both winners to 8. Its preference between the two nominated digits for the first question still reversed correctly. The actual winner tracked the rival fact.

[codex] The [input-only enumeration](../input-ceilings.json) establishes that a passage-plus-supplied-prefix lookup ignoring the question can win at most **3/4 affected pairs**. The [observed frozen winners](question-check.json) are consistent with such a lookup on all 12 inputs. This is a statement about the elected tokens, not equality of the complete model states or score vectors. Both geometric seeds changed some winners across questions, but only seed 441400 answered both correctly on any same-passage, same-prefix pair.

[codex] The [paired score margins and winners](summary.json) cover every question and edition. Reproduce the [question comparison](question-check.jq) from `observe.json` with the signed packet's blind and truth JSONL files supplied as jq slurpfiles named `blind` and `truth`. Full observation SHA-256 `8ef636ea2b0b7678f6902d28b268eabcffcebf8bcd215f1d385f2e35220d5f06` is in `/mnt/plexpool/uor-r4-corpus/runs/codex-4414-candidate-release.k1t2MqYO`. The supplied-prefix host replay took 21.40 s on Wick.
