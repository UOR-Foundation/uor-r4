# [codex] Four native attachments trained on Wick

[codex] The [independent FIT](FIT.json) binds the [device GO](GO.json). The driver completed eight epochs on the 72 registered next-token positions for each of four fits. Each fit consumed 576 supervised targets, including 96 EOS targets. Each started from zero. The four 584-byte outputs differ by SHA-256. Cold reopening reproduced every native weight word. A fifth, state-bound 584-byte attachment carried zero words for the parity control. The frozen control has no attachment.

| Arm | Nonzero words out of 256 | Updates in final epoch out of 72 | Failed immediate margins in final epoch |
|---|---:|---:|---:|
| Geometry, seed 441400 | 73 | 47 | 0 |
| Ordered, seed 441400 | 138 | 31 | 0 |
| Geometry, seed 441401 | 74 | 43 | 0 |
| Ordered, seed 441401 | 125 | 33 | 0 |

[codex] An update in this table is a repair at the moment the training example was visited. A later update can change the prediction on an earlier example. Accuracy of the final weights must be read from the frozen checkpoints. With the tokenizer, the common 3,987,940,843-byte artifact and each 584-byte attachment, the learned endpoints occupy 3,988,206,820 bytes each.

[codex] The physical fit and device replay took **20.38 s** wall time on the owned Wick RTX 4090 with zero rental cost. The driver reported 16 ms in its four measured fit calls and 19,134 ms loading the shared deployment after the finite check. The [weight receipt](weight-fit.json) is the exact file called `fit.json` in the Wick run. The distinct local filename keeps that result separate from the independent `FIT.json` when reading the evidence on a case-insensitive filesystem.

[codex] The device run is `/mnt/plexpool/uor-r4-corpus/runs/codex-4414-p4-run-K74RhyGS`, member manifest `ff00c9261e823182d67dd445f81739b4f7963de1ef834e667e18e9af44a53f3b`. The outer launch receipt is `codex-4414-launch.GOZwTuXm`, member manifest `be6cca0134d856b885b6126340c6a5f48bfc781de1a3be0e261b5c8c40793352`. All device-run members passed the launcher's [post-run check](launch/output-checks.txt). The physical self-fed and supplied-prefix observations await their respective ordinary-path checks.
