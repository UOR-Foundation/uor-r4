# Independent persistent cursor replay

Run the audit on Wick with jq 1.8.1. Use a new output path alongside the frozen run. The inputs are the sealed writer dispatch, the new writer trace, the separate earlier one-step observer's full prediction array, and independently tokenized grades.

```sh
AUDIT=docs/labs/question-causal-state/persistent-audit
jq -ne -L "$AUDIT" \
  --slurpfile dispatch "$RUN/paired/writer-input.json" \
  --slurpfile predictions "$RUN/results/predictions.json" \
  --slurpfile stock "$RUN/independent/stock-one-step.json" \
  --slurpfile grades "$RUN/independent/grades.json" \
  -f "$AUDIT/audit.jq" > "$OUT/persistent-audit.json"
```

The audit binds all reached IDs and their captured prompts, compares the retained lexical, promoted, and one-step replies and all 23 raw words to the earlier executable, and recomputes exactness including the terminal EOS and the first wrong token at unequal lengths. It independently reconstructs the source selection policy for every emitted step on each retained or discarded pass, checks the source IDs against the prompt or generated prefix, checks the next native cursor, and compares the raw native proposal to the promoted trace while both arms share that pass and prefix. The report records both addresses and token IDs for offsets 3–5 and the first wrong step. The native entry words describe the proposal even when the intervention supplies the actual token. The recorded actual cause identifies that substitution. A stock EOS proposal takes precedence in the persistent arms. The historical one-step control keeps its original behavior, and any change to EOS in that control is visible in its per-pass events.

The policy starts at output offset 3 after the observed opener IDs `[2997,1541,435]` and uses a supplied job role and separator-inclusive entry position where applicable. It resets each generation pass and releases after period token 16, a protocol boundary or an invalid candidate. The protocol boundaries tested here are BOS, EOS, newline, and any position within these exact marker sequences, `[55,2728,28]` for User and `[35,560,652,714,28]` for Assistant. Prompt source regions in the summary use those same markers. A no-proposal exhausted pass has no EOS event. Once a step changes the actual trajectory, the new native proposal is validated against its raw words and the actual available context.

To audit the earlier committed cursor fixture as JSON Lines, from the repository root run:

```sh
PRIOR=docs/loop/tasks/m2-train-grounded-replies/codex-cursor21
jq -ne -L "$AUDIT" \
  --slurpfile dispatch "$PRIOR/capture/dispatch.json" \
  --slurpfile predictions "$PRIOR/evidence/steps-primary.jsonl" \
  --slurpfile grades "$PRIOR/evidence/grades-primary.json" \
  -f "$AUDIT/historical.jq" > "$OUT/historical-audit.json"
```

For the supplemental fixture, use `supplemental/dispatch.json`, `evidence/steps-supplement.jsonl`, and `evidence/grades-supplement.json`. The historical report preserves the matched cases by requiring a promoted source reread at the first mismatch, correctly advancing one token at that mismatch, and observing the literal address sequence 11, 12, 11.
