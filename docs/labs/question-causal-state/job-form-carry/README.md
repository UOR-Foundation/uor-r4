# Post-home job form and sentence history

This frozen D11 serving diagnostic compares form restriction with sentence-local history after the previous post-home job-opener control. It keeps the actual first job copy, home entry, addressed home span, selective retry, and guarded post-home lookup.

| Policy | Post-home lookup | Forms after the selected opener | Row history after the selected opener |
| --- | --- | --- | --- |
| `baseline` | Previous empty Nothing | Original | Global |
| `job-neutral` | Previous neutral job control | Original | Global |
| `form` | Previous neutral job control | Only the winning job form | Global |
| `history` | Previous neutral job control | Original | Sentence-local |
| `both` | Previous neutral job control | Only the winning job form | Sentence-local |

The carry starts only after the guarded lookup actually selects and emits the native source-less `Entry::Token(2997)` under form 1223. The private history starts with that actual opener and uses the unchanged `History::push` operator. Both histories update from the actual emitted IDs and source addresses. The actual source from each emission becomes the live cursor. The sentence-local history affects the row query, including its own, tail and shared key traversal, ranking and read-failure evidence. The source reads still use the native place in the original prompt and emitted stream. The ladder still sees the full native token window.

A native period ends carry after that token updates the global history. The next actual lookup uses the original forms and global history. EOS, exhaustion, the cap and pass reset likewise end carry. The diagnostic supplies no successor rows or tokens and never restarts the job copy.

Each packet row retains `id`, `prompt` and `baseline`. Passes add nullable `job_carry`, with the actual anchor and both packed histories after it. Each subsequent decision records its global and local address before and after, effective history, actually consulted native rows and their outcomes, and the emitted token and source. A native exhaustion is a lookup event without an emission. The first real lookup after a period is available in `restore_lookup`. Pass-local traces include discarded passes.

## Replay

Use a private copy of `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-post-home-intent/source`. Its `crates/uor-r4-discrete/src/conjunction.rs` hashes to `f13be344ffd5d0e3dc3846391d46f98a33af9754968541f18785b6c1db871672`. Put this package at `docs/labs/question-causal-state/job-form-carry` in that copy.

```sh
p=docs/labs/question-causal-state/job-form-carry
patch --fuzz=0 -p1 < "$p/native.patch"
cp "$p/persistent_cursor_diagnostic.rs" "$p/job_carry.rs" crates/uor-r4-discrete/src/
export CARGO_TARGET_DIR="$OWNED_RUN/target"
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml job_carry_ -- --nocapture
cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
for policy in baseline job-neutral form history both; do
  "$CARGO_TARGET_DIR/release/job-form-carry-trace" "$D11" "$policy" home-writer-input.json > "$policy.json"
done
jq --slurpfile old previous-baseline.json -f "$p/verify-predecessor.jq" baseline.json
jq --slurpfile old previous-job-neutral.json -f "$p/verify-predecessor.jq" job-neutral.json
```

For historical parity use the previous unit's `capture/home-writer-input.json` with its matching baseline and job-neutral result. The replay comparison removes only `job_carry` and checks the full records. The finite controls select between competing existing forms and distinct global and local addresses, exercise original-address source progression through a period, and confirm global address and form restoration while preserving the live cursor. Separate controls cover native exhaustion, EOS, ladder fallback, cap without a lookup, and retry-local initialization.
