# Reproducing the post-third-period experiment on Wick

Use the archived verified-retry native source from the [H+3 experiment](../codex-witness21/REPORT.md). The frozen D11 SHA-256 is `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. The ordinary client uses the same model and tokenizer for both members of each fresh pair.

1. Validate the [capture](capture/README.md), strict native packet, source addresses, shared actual assistant history, reference lengths and novelty scans. Use separate input and output paths on replay.
2. Build the [native post-third diagnostic](../../../../labs/question-causal-state/third-period-lookup/README.md) on a private copy of the preceding source. Reproduce native, stored-nothing, stored-home, populated-nothing, and populated-home outputs on the same strict packet. Rebuild cleanly and compare the raw packets. Reproduce the older verified-retry writer on the same prompts.
3. Build the existing Rust panel's `grade-release` and `check-job-source` under the run's `independent/target/release`. The [grader](evidence/grade-wick.sh) independently tokenizes the three- or four-sentence reference, checks the shared third-period boundary and original source, and compares whole emitted sequences through EOS. It projects the five class-blind raw arms into correct/swapped views by manifest ID and condition only after generation.

```sh
n=/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-third-period
unit=docs/loop/tasks/m2-train-grounded-replies/codex-third21
"$unit/evidence/grade-wick.sh" "$n" "$n/grade-replay"
```

[Per-prompt first/retained token grades](evidence/grades.json) · [Paired state swaps](evidence/pairs.json) · [Outcome counts](evidence/outcomes.json) · [Independent FIT](FIT.md)

The compressed archive is on Wick at `/mnt/plexpool/uor-r4-corpus/archives/codex-third-period-20261121/evidence.tar.zst`, with a second verified copy at `~/uor-r4/local/codex/third-period-20261121/` on the workstation. Readback of the five compressed primary streams matched the live hashes. The private Hugging Face upload hit the account's private storage limit. The independent final and predispatch manifests are relative to the archive's `audit/` directory. [Archive digest](evidence/archive.sha256) · [Audit receipts](evidence/AUDIT.sha256) · [Fresh writer receipts](evidence/writer-fresh.sha256)

## Timing of the independent decision and its written record

The independent reviewer sent GO to the lead at **01:41:57.323 UTC on 22 November** (Codex collaboration call `call_4b9ecc5380804a3a8fa41ecdf1c5ead3`). The message authorized all constant states and said the FIT file was being written. The Wick writer preflight finished at 01:41:59. The lead released the writer at 01:42:01.525 and confirmed the preflight identity at 01:42:11.371. The first held arm started at 01:42:27.504. The sidecar named `audit/FIT.predispatch.md` was written at 01:42:32.236, and `audit/PREDISPATCH.sha256` at 01:42:32.412. The GO preceded dispatch; the written sidecar and its checksum reached Wick after the five primary arms had started. File digests establish content identity. The collaboration timestamps establish the ordering of review and release.
