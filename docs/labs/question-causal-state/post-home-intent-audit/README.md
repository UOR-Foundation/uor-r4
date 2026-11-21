# Independent post-home intent and row-population audit

Run on Wick against the exact earlier combined executable and the eight address-only policy outputs. The causal checker reads a single JSON object keyed by the eight policy names, with the full predictions array under each key. Both historical and fresh analysis use the same checker. Use the earlier factorial `both` executable output on the exact writer packet as `PRIOR`.

```sh
COMMON=docs/labs/question-causal-state/persistent-audit
RETRY=docs/labs/question-causal-state/retry-audit
RELEASE=docs/labs/question-causal-state/home-release-audit
AUDIT=docs/labs/question-causal-state/post-home-intent-audit

jq -ne -L "$COMMON" -L "$RETRY" -L "$RELEASE" -L "$AUDIT" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile prior "$PRIOR" \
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

The causal verifier compares each retained and discarded baseline pass to the earlier writer after dropping only the new form-route and probe receipts. It checks the unchanged job and home span, exact pre-decision history and selective retry. At the post-home decision it verifies the own-row allocation and support, mask eligibility, native order, unchanged stored rows, winner, source attribution and fallback. Later form accesses must use the original promotion. A placed lexical token has a null source. The scorer, rather than a replacement emitter, must return the chosen action.

The paired grading compares the actual earlier errors, both complete reference sequences through EOS, the third job opener and any ensuing job source. It separately reports paired equality of original form routes, full ordered lookup addresses, row contents and native actions. That distinction supports a test of endogenous behavior under the prior control and a separate test of capability under class-blind populated rows.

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
  --slurpfile pairs "$CAPTURE/user-intent-diff.json" \
  --slurpfile manifest "$CAPTURE/manifest.json" \
  --slurpfile records "$CAPTURE/records.jsonl" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  -f "$AUDIT/cue.jq" > "$OUT/cue.json"
```

Join the independently graded baseline to the sealed cue offsets to examine the paired query fields and choices.

```sh
jq -ne --slurpfile cue "$CAPTURE/user-intent-diff.json" \
  --slurpfile grade "$OUT/grade.json" \
  -f "$AUDIT/pair-delta.jq" > "$OUT/pair-delta.json"
```
