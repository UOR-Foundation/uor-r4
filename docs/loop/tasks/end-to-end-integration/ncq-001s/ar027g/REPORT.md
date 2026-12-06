# AR-027g: Native selected-value projection and copy-gradient distinction

**Actual native result, no model promotion.** Original native next-BPE gradient pipeline, frozen UORBFY04 checkpoint and ByteBPE tokenizer, all 24 original TRAIN cases; no target/source oracle. Read-only traces of selected value equality, raw dr dot value, integer rounding, copy-gradient differentiation and cursor suppression.

The original native backward per-selected-entry derivative is formed from read_dp = round_shift_i64(sum_d dr[d]*mem.values[picked_i][d],15), plus copy dp when applicable; then dp_i is mean-centered as dz_i = dp_i - floor(sum(dp)/k). Uniform dp across selected entries annihilates score differentiation.

| Native group counters across 24 true-target TRAIN cases | Ring1 | Ring7 |
| --- | ---: | ---: |
| Selected read groups | 780 | 780 |
| Singleton groups | 403 | 338 |
| Groups with differing selected value vectors | **756** | **756** |
| Groups with differing raw value-dot-dr | **5** | **0** |
| Groups with differing rounded read dp | **5** | **0** |
| Groups with differing copy dp | **5** | **0** |
| Groups with differing combined dp | **5** | **0** |
| Groups with nonzero combined dp | 24 | 24 |
| Nonzero centered dz entries | **10** | **0** |
| Groups with raw read differences rounded away entirely | 0 | 0 |
| Groups with copy cursor suppression | 0 | 0 |

**Mechanism clarified:** Ring7 selected value vectors are not all identical (756/780 groups differ), but the actual raw dot products against the original native readout-gradient dr are uniform. Therefore the integer rounding step is not the first observed cause of uniformity. Copy dp is also uniform and cannot restore relative selected-source credit. This observation is bounded to the original 24 TRAIN cases; it does not prove the architecture can never represent relational differences. Next falsifier: inspect dr support and per-pair value difference support at score-gradient-active token steps. No change to native forward, score-gradient formula or model; no checkpoint promotion.

Both release native runs exited 0 with 100 JSONL records each, SHA256 verified and byte-compared to mirrored Plexpool. Saved-only independent audit PASS: evidence/value-projection-audit.json. Raw evidence on NVMe and mirrored Plexpool. S21 TEST unopened, no GPU rental. Earlier semantic evaluation remains negative: 0/12 reciprocal physical source selection.
