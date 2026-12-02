# Independent relocated request and job-form carry audit

Run on Wick with both frozen prior writer outputs and five new policy outputs. Pass the predictions as one JSON object keyed by policy, with the full prediction arrays as values. Historical and fresh data use the same causal verifier.

```sh
COMMON=docs/labs/question-causal-state/persistent-audit
RETRY=docs/labs/question-causal-state/retry-audit
RELEASE=docs/labs/question-causal-state/home-release-audit
PROBE=docs/labs/question-causal-state/post-home-intent-audit
AUDIT=docs/labs/question-causal-state/job-form-carry-audit

jq -ne -L "$COMMON" -L "$RETRY" -L "$RELEASE" -L "$PROBE" -L "$AUDIT" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile prior_baseline "$PRIOR_BASELINE" \
  --slurpfile prior_job "$PRIOR_JOB_NEUTRAL" \
  --slurpfile predictions "$POLICIES_JSON" \
  -f "$AUDIT/compare.jq" > "$OUT/causal.json"

jq -ne -L "$COMMON" \
  --slurpfile manifest "$CAPTURE/manifest.json" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile spans "$CAPTURE/home-source-spans.json" \
  --slurpfile cap "$CAPTURE/reference-cap-check.json" \
  --slurpfile audit "$OUT/causal.json" \
  --slurpfile grades "$GRADES" \
  -f "$AUDIT/grade.jq" > "$OUT/grade.json"
```

The causal checker requires the prior baseline and prior neutral opener control to reproduce every retained and discarded pass. It verifies identical trajectories through the supplied native opener on the carry policies. It reconstructs both packed histories from actual emitted tokens and their source addresses. It checks the effective row address, native cursor and candidate ranking, native EOS and fallback, unchanged selective retry and original form restoration after a period.

The grading checker independently verifies full replies through EOS and first wrong or missing IDs. It scores retained and first passes separately, then links unresolved misses to the local opener and verifies whether the retry removed the opportunity. It reports the original job source across the third sentence independently of surface token correctness. The shared two-sentence reference counts once in the overall tally and once in each near/away pair comparison.

The capture and placement commands verify both normalized bytes and prompt IDs, genuine first assistant history, fixed job source, moved home source and actual period lookahead.

```sh
jq -ne -L "$COMMON" \
  --slurpfile manifest "$CAPTURE/manifest.json" \
  --slurpfile records "$CAPTURE/records.jsonl" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile prior_dispatch "$CAPTURE/writer-input.json" \
  --slurpfile spans "$CAPTURE/home-source-spans.json" \
  --slurpfile historical "$EARLIER_MANIFESTS" \
  -f "$AUDIT/cohort.jq" > "$OUT/capture.json"

jq -ne -L "$COMMON" \
  --slurpfile placements "$CAPTURE/placement-captured.json" \
  --slurpfile planned "$CAPTURE/placement-plan.json" \
  --slurpfile manifest "$CAPTURE/manifest.json" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile spans "$CAPTURE/home-source-spans.json" \
  --slurpfile records "$CAPTURE/records.jsonl" \
  -f "$AUDIT/placement.jq" > "$OUT/placement.json"
```

The cause receipt binds a failed and successful source read to the original job address and genuine first assistant token window, then links the first carry difference and the next global output.

```sh
jq -ne -L "$COMMON" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile records "$CAPTURE/records.jsonl" \
  --slurpfile causal "$OUT/causal.json" \
  --slurpfile grades "$OUT/grade.json" \
  -f "$AUDIT/causes.jq" > "$OUT/causes.json"
```
