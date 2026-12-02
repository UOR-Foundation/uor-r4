# Independent job-value release audit

On Wick, compare the release writer with the pinned previous persistent writer on the exact same dispatch. Supply the full old predictions, including its `combined` arm and both passes when the native writer retried. Use an output directory separate from the original captures.

```sh
COMMON=docs/labs/question-causal-state/persistent-audit
AUDIT=docs/labs/question-causal-state/release-audit
jq -ne -L "$COMMON" --arg mode comparison \
  --slurpfile dispatch "$DISPATCH" \
  --slurpfile prior "$OLD_PREDICTIONS" \
  --slurpfile predictions "$PREDICTIONS" \
  -f "$AUDIT/audit.jq" > "$OUT/causal.json"

jq -ne -L "$COMMON" \
  --slurpfile audit "$OUT/causal.json" \
  --slurpfile predictions "$PREDICTIONS" \
  --slurpfile grades "$GRADES" \
  -f "$AUDIT/grades.jq" > "$OUT/graded-cohort.json"
```

Use `--arg mode baseline` for a historical replay containing only the baseline arm. The causal check strips the five new step fields and the two new pass fields from the baseline, then requires full structural equality with the prior combined arm. Integer arrays are compared in order, including the genuine prompt, emitted prefixes, raw proposals, actual emissions, and source indices on each matched pass. At the release decision the forced arm must still obtain the identical baseline proposal. The signal arm must clear the incoming source before the lookup and emit the resulting proposal unmodified. Each pass starts with the flag clear, and the only trigger is the period emitted by copying from the combined path. A native proposal of EOS retains its raw words and concrete source, if any. A forced substitution has no concrete source and must follow a non-EOS native proposal. An exhausted decision records its cursor fields without emitting EOS.

The release receipt includes both raw proposals where the baseline has a proposal at the same decision. The source-suppression count describes the lookup input. The proposal-change count excludes the two cursor words, so a changed cursor by itself does not show a change in proposal content. The receipt preserves changed sources, routes, and other native words when the token ID stays the same. An unmatched pass or missing baseline proposal has no corresponding proposal-change judgment.

The grade check uses the separately tokenized full references and recomputes first mismatch, through-period match, exact next boundary token, through-text match, terminal EOS, and exact whole reply. It verifies that each stop/continue pair shares its reference through the same first period, that EOS immediately follows that period only in the stop reference, and that the continuation reference has a second period and its own final EOS. Expectation text and token IDs enter only grading. Counts describe the diagnostic cohort and retain unreached attempts.
