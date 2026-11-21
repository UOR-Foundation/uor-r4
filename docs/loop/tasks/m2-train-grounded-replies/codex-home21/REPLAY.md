# Reproducing the home-entry comparison on Wick

The run directory is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-home-entry`. The model is the frozen `order-free-seed1.d11` from the sibling `20261121-orderfree-trunk/codex-reader` directory. Its SHA-256 is `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. The ordinary client served the first reply and appended it through EOS before the second user turn. Both cursor arms take the same captured prompt.

1. Reproduce the [ordinary capture](capture/README.md) or verify its archived `PRESEAL.sha256` and `CAPTURE.sha256`. The paired packet and answers are available to the grader. The native writer receives only the dispatch projection, including the supplied job and home entry addresses.
2. Follow the [native package instructions](../../../../labs/question-causal-state/home-entry/README.md) for the private source overlay and historical preflight. Run inherited and rebase separately on the extended dispatch. Keep the two outputs in `results/inherited.json` and `results/rebase.json` inside a new run directory.
3. Build the existing Rust panel's `grade-release` and `check-job-source` from this revision. The script below expects those binaries under `independent/target/release`. It verifies the frozen stock and previous selective binaries by digest, reproduces the ordinary client's second reply, reconstructs both references from the captured facts and scores the returned native IDs, including the terminal EOS. Choose a new output directory for each run.

```sh
run=/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-home-entry
unit=docs/loop/tasks/m2-train-grounded-replies/codex-home21
"$unit/evidence/grade-wick.sh" "$run" "$run/grade-replay"
```

[Per-reply inherited grades](evidence/inherited-grades.json) and [entry grades](evidence/rebase-grades.json) contain the gold and returned IDs, rendered text, and first wrong position. Positions are zero-based. In both files `baseline` denotes original promoted forms. `correct` selects the supplied nothing state on stop and supplied home state on continue. The mixed diagnostic in [comparison.json](evidence/comparison.json) selects `correct` on stop and `baseline` on continue. The [per-reply cursor trace](evidence/trajectory.json) uses original promoted forms throughout. Its home span is half-open and includes a leading separator even when tokenized separately. The span end belongs only to the scorer. For independent reconstruction from native pass records, see the [audit](FIT.md).

The full native predictions, clean replays, capture, package, independent grades and audit data are archived on Wick at `/mnt/plexpool/uor-r4-corpus/archives/codex-home-entry-20261121/evidence.tar.zst`. Its SHA-256 is `a0f406f52134ba1a2523a95d0ea4fbd3837f9d306881de80c33d833c3a0b56bf`. Decompression passed and extraction of the fresh treatment output reproduced its raw digest. A second compressed copy passed the same SHA-256 and decompression checks on the laptop. The private Hugging Face dataset declined the upload because its storage quota was full. [Archive checksum](evidence/archive.sha256) · [Separate final audit receipts](evidence/receipts.sha256)
