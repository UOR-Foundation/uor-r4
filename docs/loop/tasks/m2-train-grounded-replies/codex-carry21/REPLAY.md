# Reproducing the relocated request and job-form carry diagnostics on Wick

The Wick ZFS run root is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-relocated-job-carry`. The source overlay is relative to the authenticated predecessor `20261121-codex-post-home-intent/source` in the same runs directory. The D11 digest is `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. The tokenizer digest is `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`.

1. Verify the [ordinary-client capture and placement recipe](capture/README.md), including the first assistant reply, actual prompt ranges and post-period token on each member of the triplet. The two-sentence stop is named `continue` in the packet because it continues past the first job period. Near and away share the same three-sentence reference.
2. Rebuild the [private native overlay](../../../../labs/question-causal-state/job-form-carry/README.md) and reproduce the five policy packets under `results/` on identical extended prompts. Preserve all native passes, including those discarded by selective retry.
3. Build the Rust panel’s `grade-release` and `check-job-source` under `independent/target/release`. The command below reconstructs reference IDs, verifies the original user source and actual placement, grades full returned and individual generated passes through EOS, then projects the native reads and retry events. Use a new grade directory on every replay.

```sh
run=/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-relocated-job-carry
tasks=docs/loop/tasks/m2-train-grounded-replies
"$tasks/codex-carry21/evidence/grade-wick.sh" "$run" "$run/grade-replay" "$tasks/codex-post-home21/evidence"
```

[Returned grades and pass scores](evidence/grades.json) contain token IDs including EOS, terminal reason and first error. [Matched-placement queries](evidence/placement.json) use every native key field. [Outcome counts](evidence/outcomes.json) score each unique conversation once; the 64 shared stop rows serve both explicit pair comparisons. The prior panel’s scorer-only lookup table is fitted on its prior frozen baseline and applied to new replies, counting ambiguous or unseen signatures as abstentions. It supplies no native input. [Transfer and paired summary](evidence/paired-summary.json) · [Independent FIT and receipts](FIT.md)

The compressed evidence archive on Wick is `/mnt/plexpool/uor-r4-corpus/archives/codex-relocated-job-carry-20261121/evidence.tar.zst`. Its [SHA-256](evidence/archive.sha256) is `d1377282b03b6cb47212206b11711815e4f592a66df7e2ee88ca135806bb45b7`. Extracting and hashing the five archived primary prediction streams reproduced their live hashes. A second verified copy is in `~/uor-r4/local/codex/relocated-job-carry-20261121/` on the owner workstation. The private Hugging Face store rejected the upload because the account had reached its private storage limit. A fresh replay of the entire grading directory compared byte-identical on Wick. The [independent receipt list](evidence/receipts.sha256) pins the audit evidence on the run host.
