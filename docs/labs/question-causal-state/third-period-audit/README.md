# Independent third-period lookup audit

Run on Wick against the sealed capture and raw writer packet from the [third-period order](../../../loop/tasks/m2-train-grounded-replies/codex-third21/ORDER.md). The audit reconstructs the exact target from the reference manifest and frozen tokenizer, pairs the actual user and assistant histories, and checks the five independently dispatched constant policies. Correct and swapped policies are assembled only during scoring of the same prompt ID.

## Predispatch

1. Verify `PRESEAL.sha256`, `CAPTURE.sha256` and `frozen-inputs.sha256` from the capture directory.
2. Re-run frozen `conversation-overlap TOKENIZER TRAIN MANIFEST` for `manifest.json` and `train-value-input.json`. Use the latter to check individual value strings as bare and space-prefixed token sequences. Compare to the captured overlap files.
3. Build the reconstruction executable and run the cohort and finite checks. `SOURCE` is a repository worktree with this audit, tokenizer and shared jq modules available.

```sh
LABS="$SOURCE/docs/labs/question-causal-state"
CHECKS="$LABS/third-period-audit"
CAPTURE="$RUN/capture"
RESULTS="$RUN/results"
CARGO_TARGET_DIR="$OUT/ref-target" cargo build --locked --offline --release --manifest-path "$CHECKS/Cargo.toml"
"$OUT/ref-target/release/third-period-reference" "$TOKENIZER" "$CAPTURE/manifest.json" > "$OUT/gold.json"

jq -ne -L "$LABS/persistent-audit" \
  --slurpfile manifest "$CAPTURE/manifest.json" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile addresses "$CAPTURE/checked-dispatch.json" \
  --slurpfile home "$CAPTURE/home-source-spans.json" \
  --slurpfile cap "$CAPTURE/reference-cap-check.json" \
  --slurpfile gold "$OUT/gold.json" \
  --slurpfile historical "$CAPTURE/past-capture-index.json" \
  --slurpfile train_turns "$OUT/train-turns.json" \
  --slurpfile train_values "$OUT/train-values.json" \
  --slurpfile records "$CAPTURE/records.jsonl" \
  -f "$CHECKS/cohort.jq" > "$OUT/cohort.json"

cmp "$RUN/fixture/third-period-controls.jsonl" "$RUN/fixture/clean-third-period-controls.jsonl"
jq -se -L "$LABS/persistent-audit" -f "$CHECKS/finite.jq" \
  "$RUN/fixture/third-period-controls.jsonl" > "$OUT/finite.json"
```

For the three calibration packets, compare primary native and clean native raw outputs byte for byte. Drop only `.baseline.passes[].third_period` from each calibrated primary native record and compare the entire resulting JSON to the original verified #4150 output.

## Fresh raw outputs

The trace check independently follows each pass, verifies native token/source words against the prompt and emitted prefix, checks the retry disposition, and compares the full native output with the preceding verified writer’s run on this exact dispatch. At the guard it checks the original global history and cursor, rediscovers the qualified selected entry or ordinary ladder fallback, and checks that the populated arms use identical placements. It compares pre-lookup raw transitions and post-lookup transitions when the selected token/source is equal to Native. The exact scorer compares first and returned tokens through EOS, grades full matched pairs and retains the first wrong token and fourth-sentence reads with native provenance. Repeat both commands with `prefix=clean-` and compare the outputs byte for byte.

```sh
prefix=
jq -cne -L "$LABS/persistent-audit" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile native "$RESULTS/${prefix}native.json" \
  --slurpfile sn "$RESULTS/${prefix}stored-nothing.json" \
  --slurpfile sh "$RESULTS/${prefix}stored-home.json" \
  --slurpfile pn "$RESULTS/${prefix}populated-nothing.json" \
  --slurpfile ph "$RESULTS/${prefix}populated-home.json" \
  --slurpfile prior "$RESULTS/prior-verified.json" \
  -f "$CHECKS/trace.jq" > "$OUT/${prefix}trace.json"
jq -cne -L "$LABS/persistent-audit" \
  --slurpfile gold "$OUT/gold.json" --slurpfile trace "$OUT/${prefix}trace.json" \
  -f "$CHECKS/grade.jq" > "$OUT/${prefix}grade.json"
```
