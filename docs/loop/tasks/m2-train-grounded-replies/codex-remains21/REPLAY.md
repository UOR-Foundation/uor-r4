# Replaying the supplied remaining-state experiment

Wick retained the raw experiment under `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-remaining-form`. Use a new output directory when replaying. The serving inputs are the order-free D11 (SHA-256 `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`) and its original tokenizer (SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`).

The capture's manifest binds each opaque ID to its two user turns, both target values, pair and intent. Each line of `records.jsonl` contains the original script, native ordinary client transcript and stderr as strings. Recreate the corresponding `scripts/<id>.json` and `transcripts/<id>.json` with exact bytes if replaying from Git. The treatment executable receives only the pinned forms and five writer fields (ID, supplied job role, real prompt IDs, native reply used for the stock assertion, original job entry). It runs both supplied states for every case. The grader alone assigns correct and swapped.

Build the intervention using the [instrument's native source and build instructions](../../../../labs/question-causal-state/remaining-form/README.md). Build `grade-release` and `check-job-source` from the [panel package](../../../../labs/question-causal-state/panel/Cargo.toml) on Wick. From the repository root:

```sh
unit=docs/loop/tasks/m2-train-grounded-replies/codex-remains21
run=/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-remaining-form
model=/mnt/plexpool/uor-r4-corpus/runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11
"$run/target/release/remaining-form-trace" "$model" predict "$run/capture/writer-input.json" > "$OUT/predictions.json"
"$unit/evidence/grade-wick.sh" "$run/capture" "$OUT/predictions.json" "$OUT/grade" "$run/independent/target/release"
```

The script reruns the prior combined-copy executable and checks each retained and discarded pass. It then grades the ID sequences including the final EOS, extracts the post-period lookups and verifies that the archived trace expands to the identical canonical JSON row stream. Each packed line is independent and preserves every lookup, candidate, step, reply and pass. Concatenate the numbered trace segments in lexical order and run:

```sh
cat "$unit"/evidence/steps-*.jsonl | jq -cS --arg mode unpack -f "$unit/evidence/trace-format.jq" | sha256sum
```

Compare the digest to `evidence/expanded.sha256`. The [non-author audit](FIT.md) independently verifies the causal steps and grades.

## Result custody

The primary raw predictions, prior baselines, audit and client captures remain on Wick. Git contains the losslessly reconstructible full treatment trace, ordinary transcripts, recipe and per-reply grades. An additional private-store backup at `caseyallard/uor-r4-store/results/codex/remaining-form-2026-11-21-b233dc5d` was attempted; the store rejected the commit because the account reached its private storage limit. There is no verified private-store copy. The two upload archives passed local readback under `local/codex/remaining-form/store`. [Archive checksums](evidence/store-staging.sha256)
