# Home span persistence and release

The baseline is the previous single home-entry rebase with the original promoted forms. All four policies use the same frozen D11, selective retry, job copy, native “ You live in” opener and guarded rebase to the supplied current-user home address.

| Policy | Persist addressed copy | Look up “nothing remains” after the source period |
| --- | --- | --- |
| Baseline | No | No |
| Copy | Yes | No |
| Release | No | Yes |
| Both | Yes | Yes |

After an actual rebase, the copy arm reads successive addresses using native `Next` on the actual carried source. Each native generation decision still supplies its original proposal. Native EOS and exhaustion can terminate the pass. Copy stops after the first source period, and it stops if its carry breaks or the next source is outside the current user turn. Only the emitted source and ID can change at a copy step. The original proposal words remain available for replay.

Every arm has a separate observer. It compares each emitted ID with the next ID read from the rebased source. A matching period completes the observation even where the native ladder emitted that period without a source. A mismatch closes the observer, so an incidental later period cannot arm release. The observer stops at the current turn boundary. Trace fields record ID and address agreement separately.

With release enabled, a matching source period schedules one use of the existing Nothing filter at the very next decision. The lookup uses the actual native cursor and history, ordinary promoted forms and existing candidate tiers. An eligible existing EOS entry can win. A miss uses the native ladder or exhausts. At the cap there is no next decision. The original first-job-period form lookup remains a separate event. Fresh passes and retries each start from the same unarmed state.

Each packet has one object per prompt with `id`, `prompt` and the prior `baseline` arm shape. Each pass adds `home_span` with flags, turn bound, per-step shadow comparisons, explicit `native_next` versus observation, source period, release index, pending state and stop reason. The nullable `home_release_lookup` uses the existing form-lookup record, including real keys, eligibility, winner and fallback. The writer uses the inherited strict input schema and receives no intent or gold data.

## Replay

Use a private copy of `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-home-entry/source`, where `crates/uor-r4-discrete/src/conjunction.rs` hashes to `0a6736be7b6d4c76f67902b8ccf1b1a33133e38150579886ef81716355151ed1`. Place this package at `docs/labs/question-causal-state/home-release` in that copy.

```sh
p=docs/labs/question-causal-state/home-release
patch --fuzz=0 -p1 < "$p/native.patch"
cp "$p/persistent_cursor_diagnostic.rs" "$p/home_entry.rs" "$p/home_release.rs" crates/uor-r4-discrete/src/
export CARGO_TARGET_DIR="$OWNED_RUN/target"
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml home_factorial_ -- --nocapture
cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
for policy in baseline copy release both; do
  "$CARGO_TARGET_DIR/release/home-release-trace" "$D11" "$policy" home-writer-input.json > "$policy.json"
done
jq --slurpfile old previous-rebase.json -f "$p/verify-baseline.jq" baseline.json
```

For the historical parity check, use the prior home-entry run's `capture/home-writer-input.json` and its matching `results/rebase.json`. The verifier removes the two new pass fields and projects the prior output to the original promoted-form arm. All existing raw words, passes, rebase observations and retry events must compare equal.

The finite controls demonstrate native form EOS with either directly copied or unsourced ladder period, a wrong token followed by a later period, an empty Nothing filter with both continuation and EOS from the ladder, native early EOS and exhaustion, cap before the release lookup, and stopping at the turn boundary.
