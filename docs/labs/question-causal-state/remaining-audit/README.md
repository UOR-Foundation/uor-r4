# Independent remaining-request form audit

The Wick runs use the exact older release executable and a separate clean build of the remaining-request executable. Run the audit against data from those runs. `prior` is the former release output with its `baseline` arm. `grades` is produced by `grade-release --remaining`, which independently tokenizes the sealed answer texts using the frozen tokenizer and compares the real assistant history to the captured transcript.

```sh
COMMON=docs/labs/question-causal-state/persistent-audit
AUDIT=docs/labs/question-causal-state/remaining-audit

jq -ne -L "$COMMON" \
  --slurpfile dispatch "$CAPTURE/writer-input.json" \
  --slurpfile prior "$PRIOR" \
  --slurpfile predictions "$PREDICTIONS" \
  -f "$AUDIT/causal.jq" > "$OUT/fresh-causal.json"

jq -ne -L "$COMMON" \
  --slurpfile manifest "$CAPTURE/manifest.json" \
  --slurpfile records "$CAPTURE/records.jsonl" \
  --slurpfile dispatch "$CAPTURE/writer-input.json" \
  --slurpfile audit "$OUT/fresh-causal.json" \
  --slurpfile predictions "$PREDICTIONS" \
  --slurpfile grades "$GRADES" \
  -f "$AUDIT/grade.jq" > "$OUT/fresh-graded-with-history.json"

jq -ne --slurpfile manifest "$CAPTURE/manifest.json" \
  --slurpfile audit "$OUT/fresh-causal.json" \
  -f "$AUDIT/dispositions.jq" > "$OUT/fresh-dispositions.json"
```

The causal audit requires complete structural baseline equality after dropping the new per-pass form lookup receipt. It matches pre-decision prompt and emission history, raw proposal words and cursor across every pass, verifies that only an actual copied period arms the decision, and checks that all subsequent form indices resolve against the original promotion. It recomputes traversal, slot eligibility, row ranking, source attribution and missed-read signaling from the captured native rows, then checks the corresponding proposal words. The frozen D11 binary is bound by the writer. The audit compares the recorded row contents whenever two arms consult the same address.

The grade audit independently recomputes numeric grades from the tokenizer references and raw prediction arms. It confirms the correct and swapped mapping against the sealed intent, checks the actual assistant history and job-entry token span against the captured records, and verifies 64 distinct paired cases across four wording families. A retained exact reply includes EOS. Each row keeps the first mismatched index, expected and actual token, and the release proposal where present. The dispositions receipt preserves the distinction between a retained release, a discarded release and an unreached decision.
