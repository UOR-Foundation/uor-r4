# Reproduce the post-home intent controls on Wick

The run root is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-post-home-intent`. The predecessor lives in the sibling directory `20261121-codex-home-release-factorial`. D11 SHA-256 is `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. The tokenizer digest is `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`.

1. Verify the [ordinary-client capture and edit alignments](capture/README.md). The two-sentence answer is labeled `continue` because it continues past the job period. The three-sentence answer is `extend`. Both labels are restricted to the capture, grader and audit.
2. Follow the [native reader package](../../../../labs/question-causal-state/post-home-intent/README.md) to reproduce the eight decisions under the identical, address-only input. Retain one packet per policy in the run’s `results` directory.
3. Build the existing Rust panel’s `grade-release` and `check-job-source` and place the binaries in `independent/target/release`. The grader reconstructs the gold token IDs, including terminal EOS, from each sealed question and actual fact values. Give the script an unused output directory.

```sh
run=/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-post-home-intent
unit=docs/loop/tasks/m2-train-grounded-replies/codex-post-home21
"$unit/evidence/grade-wick.sh" "$run" "$run/grade-replay"
```

The [paired state trace](evidence/paired-state.json) compares all ordered candidate queries, including the stage, tier, form, form index, history, tail and empty-read bit. It checks the instruction’s absolute prompt-token range against the independent transcript alignment. The [historical-signature check](evidence/transfer.json) is an offline measurement. It builds a lookup table only from reached requests in the earlier factorial capture, predicts a label only for signatures that had a unique historical label, then scores on the reached members of the new pairs. The native policies use none of these labels or predictions. [First error and exactness by arm](evidence/outcomes.json) · [Independent FIT and reconstruction](FIT.md)

The full packets, source overlay, clean replays, graders and audit evidence are on Wick’s ZFS pool at `/mnt/plexpool/uor-r4-corpus/archives/codex-post-home-intent-20261121/evidence.tar.zst`. The compressed archive SHA-256 is `c598bfed954a88234f43fefea5aa030e76cb787034d4119ecaf66333856beaa2`. Streaming the eight raw policy packets out of the archive reproduced their original digests. A second compressed copy on the laptop passed the same checksum and decompression tests. The private Hugging Face dataset declined the backup because its storage quota is full. [Archive digest](evidence/archive.sha256) · [Independent audit receipts](evidence/receipts.sha256)
