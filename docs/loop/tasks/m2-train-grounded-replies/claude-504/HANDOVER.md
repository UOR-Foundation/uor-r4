# Hand-over from bet 4 (slot addressing) to the trunk line [claude]

Coordinator ruling, 5 Dec 22:51Z (relay, not Casey's own words): read-side slot addressing on the frozen snapshot is closed; these assets become the trunk line's acceptance test. Nothing here has been spent.

## Sealed, unread by anyone on bet 4
| asset | where | hash | rule |
|---|---|---|---|
| H2 block 1 (held-out generator, built by a fresh agent to `claude-501` CONTRACT-H2) | Wick `~/work/claude/c501/h2` | sha256 `811172e0…facfa` | open only after the model under test is frozen and committed; record the read in `docs/program/panels.md` |
| strict panel `strict-fresh-20261205c`, 24 rows (sealed by the measurement lead) | Wick `/mnt/plexpool/uor-r4-archive/uor-r4-panels/strict-fresh-20261205c/` | `strict-fresh-24.jsonl` sha256 `d3d0b7c1…5a2c` | same; write the converter from `generate.py` (reading the generator is allowed, reading rows is not); denominator stays 24, bar 17 |

## Open generators and frames (this line's own data, not held out)
- A3: `claude-502/slot3 gen` (item hashes in `claude-502/evidence/a3-SHA256SUMS`); frames on Wick `~/work/claude/c502/out-a3/`.
- A3J joined wordings (", and" / comma-joined / no closing full stop): `claude-504/slot4 gen joined 1 200`, hash in `claude-504/evidence/a3j-SHA256SUMS`; frames on Wick `~/work/claude/c504/a3j-r1`.
- Extractor: `claude-501/extract2` (one frame in Z^64 per token; works on any UORBFY04 snapshot with the same frame tap).

## What a trunk has to change, in numbers a new snapshot can be scored against
| test on A3 validation | frozen `stage3.uorbfy04` | source |
|---|---|---|
| key the right slot from the name-end state, positions given | 92 to 98% | claude-501, 502 |
| pointer finds the value from the name-end, positions given | 94.5 to 97% | claude-501, 502 |
| find the name-end without labels (best causal probe: recall / precision) | 82 to 90% / under 51% | claude-503 |
| pick the asked sentence at the question mark from full-stop states, labels given | 35% (chance 26%) | claude-504 |
| pair read with no positions given, answer right | 80.6% and 82.5% validation, 72.0% and 69.3% TRAIN | claude-502 |

A trunk that carries the asked actor's identity to a position it can locate should move the fourth row first. `claude-503/probe1` and `claude-504/slot4 probe` rerun on new frames in seconds on CPU. These are diagnostics on generator data; the acceptance test is the sealed pair above, read once.
