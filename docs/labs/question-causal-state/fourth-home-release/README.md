# Fourth-home source entry and EOS release

This native reader diagnostic crosses two factors with each of the fixed
`populated-nothing` and `populated-home` third-period policies from #4151.
Each of the eight runs accepts the same strict input packet. Stop and continue
labels and references appear only during grading.

| Arm | Fourth-home source entry | EOS at an observed fourth-home release |
| --- | --- | --- |
| `base` | Off | Off |
| `entry` | On | Off |
| `eos` | Off | On |
| `both` | On | On |

The fourth gate requires a winning temporary Home 1553 own row at third
restore and the complete emitted home opening. It authenticates the start
against the actual second-home copy and its current-user turn. Entry uses
native `Next` from that original value address and thereafter from the
actual copied cursor up to the first period. Native EOS and exhaustion retain
precedence. EOS-only observes the original span against the actual emitted
integer IDs and cancels after the first mismatch. The first matching period
offers one subsequent native `Nothing` query using the actual history,
cursor, tail and pass flag. A temporary EOS row occupies the first non-Home
carrier's own key if vacant. Existing rows, slot eligibility, ranking,
fallback and selective retry retain their normal behavior.

Active-arm pass records add `fourth_home` with `gate`, `span` and
`eos_release`. A span event records its expected address and token, actual
address and token, and action. `observed` is a shadow event. `native_entry`
and `native_next` name physical reads. Actual entry words are in the final
`raw` trace. Proposal form and raw words are retained separately. The EOS
record includes its own-row placement, selector trace, overlay win, actual
token and source. Each emitted pass and retry has a fresh gate and span.

On Wick, take two independent copies of the sealed
`20261121-codex-third-period/source` and place this package under
`docs/labs/question-causal-state/fourth-home-release` in each. Use separate
target directories and run the following in each copy.

```sh
p=docs/labs/question-causal-state/fourth-home-release
patch --fuzz=0 -p1 < "$p/native.patch"
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml fourth_home_controls -- --nocapture
cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
for state in nothing home; do
    for arm in base entry eos both; do
        "$CARGO_TARGET_DIR/release/fourth-home-trace" "$D11" "$state" "$arm" "$SEALED_INPUT" > "$OUTPUT/$state-$arm.json"
    done
done
```

The finite fixture covers exact source entry and continuation, independent
source-less observation, populated EOS selection, missing opener, incidental
period after a mismatch, a colliding third Home row, stale second source,
early native EOS, fourth EOS collision with stored EOS or ladder fallback,
period and opener caps, and selective retry with independent pass keys.
Compare both base outputs byte-for-byte with the sealed #4151 traces on the
historical packet. On the held packet, run the original executable for both
third states for the same comparison and compare all eight primary and clean
outputs in full. The runner enforces the original D11 artifact and reader
digests. The patch and comparison test a CPU development diagnostic using the
native integer reader, with no training, artifact change or qualification
claim.
