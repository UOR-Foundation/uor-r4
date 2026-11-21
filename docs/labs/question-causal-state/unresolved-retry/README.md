# Selective retry for native read failures

The retained integer D11, form promotion, combined copy, one-decision remaining state, suffix ladder, token cap and EOS handling are inherited from the remaining-form writer. The dispatch packet uses the same strict schema. Each of the blanket and selective runs produces a separate packet containing the baseline, nothing and home choices for every input row.

The blanket policy preserves the original rule. Any top qualified pointer or copy read that fails to name a token in any consulted row sets the native missed-read flag. The first pass is discarded when this flag is set, and the reader starts the same empty-read pass from the original prompt. Every such miss is recorded with its native form and key, slot and native rank, counts, read dependency and emitting decision. An exhausted decision has no proposal or emitted token.

The selective policy tracks whether any individual miss remains unresolved. It permits two same-step source witnesses for a failed pointer. A distinct qualified source-reading entry in the selected row must independently name the exact token and prompt address that both the native proposal and the writer emission used. A successful source reading through a different row's agreement is recorded but cannot clear a miss. A row's explanation entry must independently meet the native right-count threshold. The witness must satisfy one of these tests.

- A reach-zero pointer reads its own exact anchor within the current question turn, after the preceding EOS. The failed pointer must have nonzero reach and a different anchor.
- The combined-copy transition successfully uses the supplied original job entry or the next address of the active original job copy. The attempted address must exactly match the independently witnessed native source.

A different address holding the same token leaves the miss unresolved. An unresolved miss remains set for the rest of the pass, including after another later read succeeds. The retry itself uses the unchanged empty-read pass. Source resolution establishes provenance for the emitted token and address. Correctness through EOS remains a separate grading step.

## Wick replay

Apply the patch to a private copy of `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-remaining-form/source`. The original conjunction source SHA-256 is `fbe9dae4dab2c02f2d7442009ff8cf98578a62955d5327a63e5087d13efaf4ff`. The original remaining-form module is unchanged.

```sh
p=docs/labs/question-causal-state/unresolved-retry
patch --fuzz=0 -p1 < "$p/native.patch"
cp "$p/persistent_cursor_diagnostic.rs" "$p/retry.rs" crates/uor-r4-discrete/src/
export CARGO_TARGET_DIR="$OWNED_RUN/target"
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml retry_ -- --nocapture
cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
"$CARGO_TARGET_DIR/release/unresolved-retry-trace" "$D11" blanket writer-input.json > blanket.json
"$CARGO_TARGET_DIR/release/unresolved-retry-trace" "$D11" selective writer-input.json > selective.json
jq --slurpfile old old-predictions.json -f "$p/verify-blanket.jq" blanket.json
```

The older predictions used for structural blanket parity are the sealed `results/predictions.json` under the prior Wick run. Use its matching `capture/writer-input.json` for that replay. The baseline check removes only the three new pass fields. It compares the full output structure, including all 23-word native proposal and emission records and the previous form-lookup audit. The writer sees only the inherited dispatch fields. The historical miss analysis applies the independently stored grades after generation to select the 32 exact discarded stop replies.

The finite controls exercise a direct anchor, a valid original job-copy source, an identical token at a different address, an earlier unresolved miss alongside a later successful witness, and a previously retained exact native reply with no misses.
