# Independent home persistence and release audit

Run the audit on Wick with all four policy outputs, the frozen predecessor replay and the exact address-only input. The causal audit invokes the same script for historical and fresh data.

```sh
COMMON=docs/labs/question-causal-state/persistent-audit
RETRY=docs/labs/question-causal-state/retry-audit
AUDIT=docs/labs/question-causal-state/home-release-audit

jq -ne -L "$COMMON" -L "$RETRY" -L "$AUDIT" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile prior "$PRIOR" \
  --slurpfile baseline "$RESULTS/baseline.json" \
  --slurpfile copy "$RESULTS/copy.json" \
  --slurpfile release "$RESULTS/release.json" \
  --slurpfile both "$RESULTS/both.json" \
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

The causal verifier strips the new trace fields from the baseline and requires exact predecessor equality for each retained and discarded pass. It tracks both factorial comparisons against their appropriate control. It reconstructs the uninterrupted span from the actual entry address, emitted IDs and incoming cursor. It verifies the selective retry decision, the original promotion, the packed replay history after the guarded entry and the one-step EOS candidate mask and native fallback.

The grade checker validates the separately tokenized references against the sealed span offsets, then recomputes exactness through EOS, first wrong token and both matched pair outcomes. It distinguishes a complete addressed span, a source-less surface match and an incidentally matching address without an explicit `Next` step. It records whether release selected a held EOS, obtained EOS from ordinary ladder fallback, obtained another ladder token, or exhausted the lookup.

Combine the earlier manifests into one JSON array for the separate capture check.

```sh
jq -ne -L "$COMMON" \
  --slurpfile manifest "$CAPTURE/manifest.json" \
  --slurpfile records "$CAPTURE/records.jsonl" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile prior_dispatch "$CAPTURE/writer-input.json" \
  --slurpfile spans "$CAPTURE/home-source-spans.json" \
  --slurpfile historical "$EARLIER_MANIFESTS" \
  -f "$AUDIT/cohort.jq" > "$OUT/capture.json"
```
