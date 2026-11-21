# Reproduce the release comparison

The Wick run directory is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-value-release`. The two capture directories retain their own pre-run seals and genuine client outputs. The `paired` directory is the verified union. The writer consumes only `paired/writer-input.json`. Each row includes an opaque ID, job role, actual prompt IDs, independently captured ordinary reply for parity, and the original job entry address. Intent, reference reply, value length and stop position stay in the grader. Replays should use a new output directory.

With the experiment binaries built in a private target directory on Wick, run:

```sh
"$BIN/check-job-source" --entry "$TOKENIZER" "$RUN/paired" "$RUN/paired/dispatch.json" 128
"$OLD_BIN/persistent-cursor-trace" "$D11" predict "$RUN/paired/writer-input.json" > "$OUT/stock.json"
"$BIN/release-cursor-trace" "$D11" predict "$RUN/paired/writer-input.json" > "$OUT/predictions.json"
"$BIN/grade-release" "$TOKENIZER" "$RUN/paired" "$OUT/stock.json" "$OUT/predictions.json" "$OUT/grades.json"
jq -f evidence/summarize.jq "$OUT/grades.json" > "$OUT/summary.json"
jq --slurpfile grades "$OUT/grades.json" -f evidence/decisions.jq "$OUT/predictions.json" > "$OUT/decisions.json"
```

The old combined writer is the prior persistent-cursor release; the new writer's package documents its separate source snapshot. Build the source checker and grader from `docs/labs/question-causal-state/panel/Cargo.toml`. Released artifacts use D11 SHA-256 `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302` and tokenizer SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. The grader checks both members of every pair, actual first-turn reply through EOS, first-sentence token boundary, reference text derived from both original facts, and the prior combined writer's retained and discarded steps.

The complete native trace can be reconstructed from the checked-in JSON Lines using `jq -c --arg mode unpack -f evidence/trace-format.jq evidence/steps.jsonl | jq -s .`. Packing stores all 23 words and the original proposal's source and token when they differ. The release event, incoming/effective cursor and pass metadata are retained. The run verifies equality of every unpacked native JSON object.

The packaged patch omits three lines of leading diff context from the remote run copy. Applying it with no fuzz to the unmodified source produced both Wick source files byte for byte. [Patch and resulting source checksums](evidence/shipped-patch.sha256)

## Result custody

Git records the exact ordinary captures and the losslessly reconstructible traces. Wick retains the uncompressed originals. The private Hugging Face store rejected the archive commit because the account had reached its private storage limit (zero files committed). No private-store readback is claimed. Two checksum-verified archives are preserved in the lab scratch directory `local/codex/value-release/store/`: the raw Wick output and the source/evidence record at Git head `6969f4c60cfb8342c0236e7d5bff74567f7dd76d`. Their intended store path is `results/codex/value-release-2026-11-21-6969f4c6/`. [Staged archive checksums](evidence/store-staging.sha256)
