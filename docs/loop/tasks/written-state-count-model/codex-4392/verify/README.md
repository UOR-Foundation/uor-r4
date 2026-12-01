# Independent TRAIN fixture verification

Run on Wick from a source snapshot containing the repository dependencies. Set
`fixture` to the completed TRAIN producer directory, `tokenizer` to its pinned
ordinary tokenizer, and `target` and `out` to fresh Wick paths. Keep the
generated corruption inputs in Wick custody with the TRAIN fixture.

```bash
verify=docs/loop/tasks/written-state-count-model/codex-4392/verify
CARGO_TARGET_DIR="$target" cargo build --locked --offline --release \
  --manifest-path "$verify/Cargo.toml"
bash "$verify/replay.sh" "$target/release/train-role-assertion-verify" \
  "$tokenizer" "$fixture/blind.json" "$fixture/grade.json" "$out"
```

The validator retokenizes each blind user message with the ordinary
`literal_roles_v2` encoder. It calculates byte boundaries from the decoded
original IDs and checks the exact mention, fact and value boundaries against
the separate grade. It independently verifies the literal role and provenance
wording, the roster, all matched exchanges, the fixed rival, and the source
eligibility decision for every row. For a positive source it binds the
original IDs to the complete assistant reply and EOS. This exercises
serialization and exact copy eligibility without opening a model or running
the ordinary client writer.

The factorial check also counts exact query texts and exact contexts that
each occur with both source eligibility outcomes. Those collisions establish
that a decision from the literal query alone or from the literal facts alone
cannot be right on every row. The coverage receipt records raw input SHA-256
pins. `replay.sh` sends the altered endpoint, altered quote label and altered
group to the same validator. Each must fail at its designated semantic check.

On Wick, run `bash "$verify/historical-d12.sh"` to reproduce the historical
matrix from the signed D12 TRAIN members. The script reads only the two
TRAIN members from the release manifest. It recovers the explicit incidental
mention from the `beside` template and checks that requested and excluded
markers agree with the archived grade. Unresolved role-zero mentions do not
enter that denominator.
