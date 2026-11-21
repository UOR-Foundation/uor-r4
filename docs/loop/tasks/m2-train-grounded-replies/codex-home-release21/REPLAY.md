# Replay the home copy and release experiment on Wick

The run root is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-home-release-factorial`. The source overlay starts from the earlier `20261121-codex-home-entry/source` on the same ZFS dataset. The D11 digest is `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`; the tokenizer digest is `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`.

1. Follow the [capture recipe](capture/README.md) for the genuine ordinary turns and source checks. All three members of a triplet share the first conversation, values and wording family. The native dispatch carries the two original entry addresses. The answer and home endpoint are available only to the scorer.
2. Build the [native overlay](../../../../labs/question-causal-state/home-release/README.md) in a private copy of the earlier source. Run its baseline, copy, release and both variants on the same extended dispatch and store the four JSON packets under `results/`.
3. Build the [Rust grader](../../../../labs/question-causal-state/panel/src/bin/grade-release/home_factorial.rs) and the existing `check-job-source` binary from the panel package on Wick. The grading script expects them in `independent/target/release/` under the run root. Pass an unused output directory.

```sh
run=/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-home-release-factorial
unit=docs/loop/tasks/m2-train-grounded-replies/codex-home-release21
"$unit/evidence/grade-wick.sh" "$run" "$run/grade-replay"
```

The [reference and graded replies](evidence/grades.json) include actual IDs, decoded first error, exactness through EOS, and each retained pass’s sourced home prefix. The first and second boundaries are offsets immediately after the respective periods. The checked home span records its first token address and the inclusive period address. A matching emitted token counts toward source coverage only when its native source also matches the required address. The [overview](evidence/overview.json) gives paired movement and outcomes by intent and wording. Each policy’s `*-reads.json` also records the first post-home lookup, the native winning row or fallback, and the ordered home tokens and addresses. The [independent review](FIT.md) checks all passes, including discarded retries.

The full inputs, four raw outputs, clean replays, grading code and independent audit are retained at `/mnt/plexpool/uor-r4-corpus/archives/codex-home-release-factorial-20261121/evidence.tar.zst` on Wick’s ZFS pool. The archive SHA-256 is `88d2d6ed7fa741ae7015cc583128897e915ff6813cc822bf53cea63a2b25274e`. Streaming each raw policy packet out of the archive reproduced its digest. The second compressed copy on the laptop also passed checksum and decompression checks. The private Hugging Face dataset declined this backup because its storage quota is full. [Archive digest](evidence/archive.sha256) · [Independent receipts](evidence/receipts.sha256)
