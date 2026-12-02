# Reproduce the selected-source witness test on Wick

The preceding model/control is the combined form and sentence-local-history arm in the [relocated request experiment](../codex-carry21/REPORT.md). The frozen D11 SHA-256 is `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. The experiment uses integer serving on Wick with the same supplied original job and home entry addresses. Only the retry decision at the repeated job's first value read is eligible to change.

1. Verify the [panel capture](capture/README.md). Each stop, adjacent repeat and relocated repeat in a triplet shares real first-turn assistant history and the same job/home values. In the dataset the two-sentence stop is labeled `continue`.
2. Use the [native writer](../../../../labs/question-causal-state/source-witness-retry/README.md) and frozen writer-only prompt packet to replay the four policies. Compare each to a separate clean build. Run the old combined writer on the same packet to verify the control before interpreting a policy change.
3. Build the repository's `grade-release` and `check-job-source` in the run's `independent/target/release`. The [grader](evidence/grade-wick.sh) independently uses the pinned tokenizer and actual transcript to reconstruct every expected reply, including EOS. It verifies per-policy first-pass emission/source parity, targets by native pointer identity and address, and scores both the first and returned passes. The finished run uses the following invocation, with a new output directory for each replay.

```sh
run=/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-source-witness
unit=docs/loop/tasks/m2-train-grounded-replies/codex-witness21
"$unit/evidence/grade-wick.sh" "$run" "$run/grade-replay"
```

The [paired outcomes](evidence/paired.json) distinguish retaining a correct prefix from exact completion through EOS. The [individual token grades](evidence/grades.json) include expected and emitted IDs, decoded pieces, terminal condition, first error and pass boundary. [Independent FIT and results audit](FIT.md)

Wick keeps the compressed evidence at `/mnt/plexpool/uor-r4-corpus/archives/codex-source-witness-20261121/evidence.tar.zst`. A second verified copy is at `~/uor-r4/local/codex/source-witness-20261121/` on the owner workstation. The four prediction streams extracted from the archive match the live raw hashes, the independent grade directory reproduced byte for byte, and the per-prompt terminal analysis reproduced against the clean verified packet. The private Hugging Face store rejected the upload because the account had reached its private storage limit. [Archive digest](evidence/archive.sha256) · [Writer checksum list](evidence/writer-fresh.sha256) · [Independent audit list](evidence/AUDIT.sha256)
