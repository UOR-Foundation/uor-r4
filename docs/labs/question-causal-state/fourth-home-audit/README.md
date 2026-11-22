# Independent fourth-home serving audit

The audit uses the same frozen tokenizer as the captured ordinary conversation. It independently reconstructs the three- and four-sentence references through EOS, checks genuine assistant history and the paired request edit, and verifies original job and current-user home addresses against the independently encoded tokens. It reruns complete-turn and value overlap checks against the pinned TRAIN stream and reconciles the historical scan index with the prior index plus the #4151 cohort.

Run the read-only input checks before held dispatch on Wick. The audited source is the preserved #4151 tree containing the reference package and cohort checks. The audit directory is within the new run and its `tools` directory includes these scripts and `persistent-audit/common.jq`.

```sh
"$RUN/audit/tools/prepare-wick.sh" "$RUN" "$PRIOR/source" "$PRIOR"
"$RUN/audit/tools/seal-cohort-wick.sh" "$RUN" "$PRIOR/source"
```

The raw check compares both constant-state baselines with the predecessor on the same prompts. It compares all eight primary streams with their clean rebuilds, reruns the complete scoring and provenance audit on both sets, and compares the two grade files. Inference receives the same strict input packet for every invocation. Stop selects the Nothing arm and continue selects the Home arm during grading.

```sh
"$RUN/audit/tools/grade-wick.sh" "$RUN"
```

The grader records first and retained replies including EOS, first mismatches by integer ID and step, exact pairs, reach counts, and the third and fourth source trajectories. Original-address reads require the emitted source to index the exact prompt word. The fourth native continuation requires a prior exact second-home entry, a win at the installed third-period Home row, the actual three-token opening, and contiguous native reads through the exact source period. The shadow checks emitted IDs without assigning source custody. The one-decision Nothing lookup verifies the installed or colliding keys and native winner or fallback.
