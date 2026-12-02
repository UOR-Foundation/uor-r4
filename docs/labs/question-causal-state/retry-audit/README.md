# Independent unresolved-read retry audit

The comparison uses the older frozen executable, the instrumented blanket reference and the selective execution. Compare full outputs from the same writer packet. The independent scripts use the existing shared word, error and tokenizer-reference helpers.

```sh
COMMON=docs/labs/question-causal-state/persistent-audit
AUDIT=docs/labs/question-causal-state/retry-audit

jq -ne -L "$AUDIT" -L "$COMMON" \
  --slurpfile dispatch "$CAPTURE/writer-input.json" \
  --slurpfile prior "$PRIOR_PREDICTIONS" \
  --slurpfile blanket "$BLANKET_PREDICTIONS" \
  --slurpfile selective "$SELECTIVE_PREDICTIONS" \
  -f "$AUDIT/compare.jq" > "$OUT/causal.json"

jq -ne -L "$COMMON" \
  --slurpfile manifest "$CAPTURE/manifest.json" \
  --slurpfile records "$CAPTURE/records.jsonl" \
  --slurpfile dispatch "$CAPTURE/writer-input.json" \
  --slurpfile audit "$OUT/causal.json" \
  --slurpfile blanket "$BLANKET_GRADES" \
  --slurpfile selective "$SELECTIVE_GRADES" \
  -f "$AUDIT/grade.jq" > "$OUT/grade.json"
```

The grades come from the separate Rust `grade-release --remaining` executable. It encodes expected reply texts with the frozen tokenizer and requires an explicit terminal EOS. The numeric verifier recomputes the first wrong token, expected and emitted IDs, boundary and exactness through EOS for each arm and policy. It checks both replies of each pair and retains reaching and attempted denominators.

The causal verifier checks that stripping the new trace fields reproduces the prior blanket output, including all native words on both passes. The selective first pass must match the blanket first pass apart from its disposition. Every selective retry must equal the corresponding blanket retry. The verifier reconstructs miss-row history addresses, failed pointer or pair dependencies, successful native read witnesses and source-sensitive resolution. The pointer replay covers the lookup modes exercised by the pinned artifact, including the exact pair-bound mode. The independent cohort verifier establishes the captured assistant history and absence of repeated values, IDs or questions across the older sealed cohorts.

```sh
jq -ne -L "$COMMON" \
  --slurpfile manifest "$CAPTURE/manifest.json" \
  --slurpfile records "$CAPTURE/records.jsonl" \
  --slurpfile dispatch "$CAPTURE/writer-input.json" \
  --slurpfile old_primary "$OLD_PRIMARY/manifest.json" \
  --slurpfile old_reserve "$OLD_RESERVE/manifest.json" \
  --slurpfile old_release "$OLD_RELEASE/manifest.json" \
  -f "$AUDIT/cohort.jq" > "$OUT/cohort.json"
```
