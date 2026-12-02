# Rechecking the paired comparison

The initial ordinary conversations and refreshed stock trajectories are retained in the Wick run directory `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-persistent-cursor`. Use a new output directory for a replay. The capture's records bind the two user messages, the ordinary process output, and the genuine intervening assistant reply. Decode the bound original tokenizer specified in the capture instructions.

Build the Rust verification programs from the repository root into a private target directory on Wick. The previous form-promotion observer and one-step observer are the independent controls.

```sh
CARGO_TARGET_DIR="$OUT/bin" cargo build --release --locked \
  --manifest-path docs/labs/question-causal-state/panel/Cargo.toml \
  --bin grade-ordinary --bin check-job-source

"$OUT/bin/release/check-job-source" --entry "$TOKENIZER" \
  "$RUN/paired" "$RUN/paired/dispatch.json" 160

"$OUT/bin/release/grade-ordinary" --persistent \
  "$RUN/independent/stock-one-step.json" "$TOKENIZER" \
  "$RUN/paired/manifest.json" "$RUN/paired/transcripts" \
  "$RUN/results/predictions.json" "$OUT/grades.json"

jq -n --slurpfile grades "$OUT/grades.json" \
  --slurpfile traces "$RUN/results/predictions.json" \
  -f docs/labs/question-causal-state/panel/summarize-persistent.jq > "$OUT/summary.json"
```

The grader rejects a mismatched ordinary history, an absent or extra reached row, and any change to the independently replayed promoted or one-step retained raw writer words. The source check derives the required text directly from the first user message, verifies the start of the separator-inclusive source slice, and checks that the writer dispatch uses that address. The summary gives the first wrong offset inclusive of EOS, role and wording strata, and the matched set where the previous one-step writer read 11, 12 and 11 at output offsets 3–5.

The checked-in compact trace stores one JSON object per reached conversation. To restore the native JSON object, run `jq -c --arg mode unpack -f evidence/trace-format.jq evidence/steps.jsonl` from this unit directory. Pipe the output to `jq -s .` for the array expected by the grader. The compact form stores the actual 23 words, the native proposal's last two words when different, active cursor, attempted address and action for each step of every pass. Identical treatment arms reference promotion. The release check compares the restored objects with every native prediction field.
