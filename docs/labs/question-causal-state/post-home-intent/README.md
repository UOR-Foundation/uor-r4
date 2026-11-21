# Populated post-home lookups

This frozen D11 diagnostic retains the combined home-copy and release policy. It keeps the original job copy, selective retry, natural home opener, guarded home entry, and the addressed home copy through its source period. It changes only the existing lookup immediately after that period. The input dispatch accepts the previous fields, including the two source addresses. Intent, reference tokens and span endpoints stay in the grader.

| Policy | Native mask | Transient rows | Priority |
| --- | --- | --- | --- |
| `baseline` | Nothing | none | original |
| `empty-neutral` | Neutral | none | original |
| `eos-nothing` | Nothing | EOS | original |
| `job-nothing` | Nothing | job opener | original |
| `eos-neutral` | Neutral | EOS | original |
| `job-neutral` | Neutral | job opener | original |
| `both-neutral` | Neutral | EOS and job opener | original |
| `both-neutral-reversed` | Neutral | EOS and job opener | swap only the two carrier positions when both rows were installed |

Nothing admits eligible entries that actually name EOS. Neutral admits the ordinary set of eligible native entries. The policies all use the native candidate traversal, row ranking, source operators, fallback, EOS and exhaustion. The overlay exists only for the one lookup and never modifies the frozen table. A candidate form must be in the original promoted list. An occupied key keeps its original row.

Each synthesized row is placed at the current own-row key using the actual reply-history words, token-ahead tail and retry-pass bit. Both rows use slot 0 with right count `ROW_RIGHT = 2` and wrong count zero.

- Form 1223 holds a synthesized `Entry::Token(2997)`, “ Your”. The historical first-job proposal at all 96 retained reached lookups came from form 1223's real stored entry with the same ID, native entry words and null source. The diagnostic logs that comparison on each reached pass.
- Form 9 holds a synthesized `Entry::Token(eos)`. Its native open form has gap initial position 4 and one kept closing token. Decoded packed words are `[201,55,2728,28,28]`, the initial user marker frame and final colon around the omitted body. It is a distinct existing form carrier, with no semantic EOS claim for its frozen row.

The synthesized entries are source-less literals. Selecting the job opener leaves all later generation to the frozen writer. The prior job copy stays closed, and the overlay supplies neither a later row nor an original job address at this stage.

Each packet row holds `id`, `prompt` and `baseline`. `baseline.form_route` records the unpromoted native form IDs, promoted order and raw candidate and carrier form words, even when a prompt never reaches the probe. Each pass adds `post_home_probe`. It maps the policy to the effective mask and form order, records the first-job anchor, and lists every candidate overlay key and its install, absent-form or collision status. The existing `home_release_lookup` records the actual consulted rows, entries, eligibility, winner and fallback.

## Replay

Use a private copy of `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-home-release-factorial/source`. Its `crates/uor-r4-discrete/src/conjunction.rs` hashes to `8abc1bbd483e2e2b6b4f9397bc4b6f93acc7851ee2a60c4e1cffceb833d7e608`. Put this package at `docs/labs/question-causal-state/post-home-intent` in that copy.

```sh
p=docs/labs/question-causal-state/post-home-intent
patch --fuzz=0 -p1 < "$p/native.patch"
cp "$p/persistent_cursor_diagnostic.rs" "$p/post_home.rs" "$p/remaining_form.rs" crates/uor-r4-discrete/src/
export CARGO_TARGET_DIR="$OWNED_RUN/target"
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml post_home_ -- --nocapture
cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
for policy in baseline empty-neutral eos-nothing job-nothing eos-neutral job-neutral both-neutral both-neutral-reversed; do
  "$CARGO_TARGET_DIR/release/post-home-intent-trace" "$D11" "$policy" home-writer-input.json > "$policy.json"
done
jq --slurpfile old previous-both.json -f "$p/verify-baseline.jq" baseline.json
```

The historical comparator uses the prior factorial run's `capture/home-writer-input.json` and matching `results/both.json`. Baseline parity excludes only the new arm form route and pass probe fields. The finite controls verify the native mask and support tie, rejection on an absent form or occupied key, cap and early EOS guards, original downstream decoding after a native winner, and separate first-pass and retry keys.
