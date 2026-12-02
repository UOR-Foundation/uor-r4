# Independent native home-entry audit

Use the frozen selective-retry executable as the prior, then run the new inherited and rebase policies on the same dispatch on Wick. The capture path supplies the original tokenized records, the address-only writer input and the separately sealed source spans.

```sh
COMMON=docs/labs/question-causal-state/persistent-audit
RETRY=docs/labs/question-causal-state/retry-audit
AUDIT=docs/labs/question-causal-state/home-entry-audit

jq -ne -L "$COMMON" \
  --slurpfile manifest "$CAPTURE/manifest.json" \
  --slurpfile records "$CAPTURE/records.jsonl" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile prior "$CAPTURE/writer-input.json" \
  --slurpfile spans "$CAPTURE/home-source-spans.json" \
  -f "$AUDIT/source.jq" > "$OUT/source.json"

jq -ne -L "$COMMON" -L "$RETRY" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile prior "$PRIOR" \
  --slurpfile inherited "$INHERITED" \
  --slurpfile rebase "$REBASE" \
  -f "$AUDIT/compare.jq" > "$OUT/causal.json"

jq -ne -L "$COMMON" \
  --slurpfile manifest "$CAPTURE/manifest.json" \
  --slurpfile dispatch "$CAPTURE/home-writer-input.json" \
  --slurpfile spans "$CAPTURE/home-source-spans.json" \
  --slurpfile audit "$OUT/causal.json" \
  --slurpfile inherited "$INHERITED_GRADES" \
  --slurpfile rebase "$REBASE_GRADES" \
  -f "$AUDIT/grade.jq" > "$OUT/grade.json"
```

The source audit checks every entry against the captured current user frame. It requires full equality with the prior writer packet after dropping the new address field. The shared retry cohort checker establishes genuine paired assistant history and the distinct value assignments before dispatch.

The causal audit strips the two new home fields to reproduce the frozen selective-retry reference, then recomputes the guard from the actually copied period and emitted opener. It checks every retained and discarded pass. The inherited and rebase traces must agree through the guarded decision apart from the rebased address and token. The original native `Next` proposal stays observable. Subsequent causal words and cursor continuity come from the emitted address. The retry verifier independently checks source provenance and the selective disposition.

The grade auditor recomputes first mismatch, through-text and exact-through-EOS from the sealed deterministic references and raw replies. For a continuation it verifies the gold home token span against the captured source span and records the subsequent native source addresses through the period and after it. The primary pair grade uses ordinary forms on both members. The mixed diagnostic uses supplied nothing for stop and ordinary forms for continuation.
