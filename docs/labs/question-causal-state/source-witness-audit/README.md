# Independent selected-source witness audit

This audit checks the original job source against the captured first user prompt and the actual first job output inside each pass. It separately replays the native losing pointer and selected surviving read at H+3, where H is the index of the selected post-home opener. The raw proposal and emission must agree in all 23 words. The source must match the earlier entry latch and the bound original user address. A selected row and its losing pointer must be independently visible in the consulted row. The legitimate address, same-token prompt aliases and same-token alternatives actually consulted in the native context are counted separately.

The four arms must preserve every generated first-pass token, source, history, consulted row, carry transition and terminal event. Off is compared against the preceding executable's combined arm over the entire record, including a discarded pass and returned retry. No miss outside H+3 can gain a certificate or change resolution. If Verified discards its first pass, the surviving retry must exactly match Off. If the verified certificate removes the last unresolved miss, the first pass itself must be the returned pass.

Use the frozen tokenizer and manifest to construct references with `source-witness-reference`. It reconstructs the expected reply from intention and independently encoded job/home values and checks agreement with the sealed reference text. The resulting arrays are consumed only by the grader. Grade First and Retained by the entire token sequence, including EOS. The three labels are `continue` (stop after two sentences), `near` (adjacent repeat request) and `away` (relocated repeat request).

```sh
labs=docs/labs/question-causal-state
audit="$labs/source-witness-audit"
jq -ne -L "$labs/persistent-audit" -L "$labs/retry-audit" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile predictions "$POLICIES_JSON" \
  --slurpfile prior "$FROZEN_BOTH" -f "$audit/causal.jq" > "$OUT/causal.json"

CARGO_TARGET_DIR="$OUT/reference-target" cargo build --release --locked --offline --manifest-path "$audit/Cargo.toml"
"$OUT/reference-target/release/source-witness-reference" "$TOKENIZER" "$CAPTURE/manifest.json" > "$OUT/gold.json"
jq -ne -L "$labs/persistent-audit" --slurpfile gold "$OUT/gold.json" \
  --slurpfile audit "$OUT/causal.json" --slurpfile cap "$CAPTURE/reference-cap-check.json" \
  -f "$audit/grade.jq" > "$OUT/grade.json"

jq -se -L "$labs/persistent-audit" -f "$audit/finite.jq" "$NATIVE_CONTROL_JSONL" > "$OUT/finite.json"
```

Supply a single object keyed by `off`, `verified`, `absent` and `wrong-address` to `POLICIES_JSON`, with each value the full writer prediction array from the named arm. `FROZEN_BOTH` is the old binary's output on the same dispatch and frozen artifact. Run the same audit once for the primary build and once for the clean build.

For the finite replay, run the runtime test called `source_witness_controls_require_actual_origin_and_preserve_later_misses` with `--nocapture` and extract its JSON lines. The checker independently verifies a real distinct native same-token address, a wrong native source returning a different token, absence, and a verified certificate followed by an unresolved native miss at a later position which still discards the pass.

The earlier `job-form-carry-audit/cohort.jq` and `placement.jq` apply to the new sealed capture under the same schema. Run `check-job-source --entry` against `checked-dispatch.json` and the frozen tokenizer to re-decode the original source span. The checked packet additionally retains the original value-start offset for this audit. The writer packet uses its existing strict form/entry-address schema.
