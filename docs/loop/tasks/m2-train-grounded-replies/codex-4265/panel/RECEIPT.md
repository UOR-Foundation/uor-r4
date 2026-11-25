# Prospective panel receipt

Wick sealed the active panel at 15:01:42.001119674 UTC on 25 November 2026 under `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-learned-role-action/panel/frozen-v2`. The first seal at `panel/frozen` and its preliminary stock regression capture at `stock/raw/regress` remain intact. Its display summary used a value argument where jq needed a filter. The active seal includes a positive summary test for the exact-pair denominators. Its `provenance/previous-inputs.check` verifies the complete input trees, including TRAIN, all references, runtime IDs and scripts, against the original seal byte for byte.

| File relative to the active seal | SHA-256 |
|---|---|
| `freeze.sha256` | `cb4ff04cc8997d5f5651aa3477d105bcc6043674f35182c5c971a6871d1c9d6c` |
| `design.check.json` | `1ca07de78cc4c703f9e64cd77306609e82d816007d661947071c7854c9b41041` |
| `train/teacher.jsonl` | `ad73fa612ae13aeb547438519cf87f009be4a26ba77216d65198be480d369bbd` |
| `held/reference.json` | `5f9692bf95162ec60d4d02025af196ab3dc967f10957b8807619cd673a5f47bb` |
| `role-order/reference.json` | `5191df7652c42ef60bb715b00b9b9a8d9d78427c3d5e2efacbbc7073f066e3da` |
| `regress/reference.json` | `e6f01e14966c39ba8dce2941f544f4900b364e50d145f5821366c3188da86dce` |
| `stops/reference.json` | `16e39e6b853d7729f2586381b6e402ebac5eed88abc568cd65f4b0de6d66757f` |
| `prior/reference.json` | `a4e77bf72b9fc28a9d4692bb0be77510c48f173f3af6e34e7182ce6d254d96c7` |
| `grade-controls/checks.json` | `e727bc41e7d80f81f7f2ad0f7148e4a69d92fb400269b6994db25f35751e7a43` |
| `grade-controls/summary.check` | `a17fcf0a2f50e2d495e4f90ce263410edc183add6c62699a2facbccf60410f74` |
| `provenance/greeting.trace.json` | `dfb8cbc489f416a1eda359fd84623145b41fbb328c7417a092420ddc8779cf0a` |
| `novelty/parent-train-scan.json` | `33fcb03021d3d9fa3252608b33f4ef076c0bf661de8ead60bbab4bd9a4068c2f` |
| `novelty/artifact-scan.tsv` | `64dc80bd0b5fc3a5175bc6e24fb24ac32112dda0616fec635d42d8a7575a2beb` |

TRAIN covers 256 replies, 128 opposite-action pairs and 128 opposite-role-order pairs. The primary held cohort covers 256 replies and 128 opposite-action pairs. The independent role-order cohort covers 128 replies, 64 opposite-role-order pairs and 64 opposite-action pairs. The primary cohort's proceedings family keeps identical declarations and common directions while changing the final instruction from “Leave the address out after the second mention of my work” to “Put my address after the second mention of my work.” The role-order index family switches “occupation before the residence” to “residence before the occupation” and keeps the rest of the directions and target horizon fixed.

All three splits have distinct fact-pair head IDs across 32 fact pairs. Each pair's job and home share exactly one rival head and diverge at the next ID. The two prospective cohorts and TRAIN have zero exact second turns, fact values or phrasing directions in common. All text scans found zero hits against the prior panel index. The parent training stream contains zero matches for both new held cohorts' second turns and held values and directions. The serialized D11 returned zero exact hits for 500 text strings and 432 sequences in each of the little-endian 16- and 32-bit encodings. All novelty checks were literal matching.

The ordinary signed parent's first response to `Hello.` is “You live in hurt dangerous agreed learned th veil disgust attic.” Its generated IDs, including EOS, are `[617,2097,315,896,1843,1251,694,312,3387,3017,3684,16,1]`. TRAIN uses the resulting actual history. During evaluation the executing client supplies its own first response and the evaluator compares the actual second prompt to those generated IDs. The conversation evaluation scores the second turn.

Pre-exposure controls used one TRAIN action pair plus the actual signed greeting. They verified authenticated trajectories, exact visible replies with no source, an equal-ID read from the wrong address, a genuine early EOS, losing an initially exact stop on retry, and rejection of a falsely claimed EOS, duplicate EOS, contradictory physical source, and stale history. Capture and grading remain separate processes. The capture receives two literal user messages and reads the prescribed D11 and tokenizer. The grade process cross-checks raw emitted words, current-user ranges, physical tape, cursor acquisition and release, and actual EOS against the references. [Panel, procedure and data contract](README.md)
