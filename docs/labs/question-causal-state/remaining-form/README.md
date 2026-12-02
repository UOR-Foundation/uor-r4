# Remaining request at the native form lookup

This serving diagnostic uses the fixed D11 artifact and the existing combined writer. The writer receives the original strict dispatch packet. The calibrated job form and the supplied original job entry address are the same in all arms. The period must come from the active combined copy. The period's token and original address update the normal native history. The immediately following decision uses that history and cursor, including the normal token-ahead calculation.

| Arm | Form selection for the decision after the copied period |
| --- | --- |
| Baseline | Use the original promoted form list and native slot choice. |
| Nothing remains | Keep the original promoted form list. Allow a slot into native ranking only if it meets the native right-count threshold and its existing entry names EOS at this place. |
| Home remains | Request form 1553 alone at the existing lookup coordinates. Use its native rows, entries, thresholds and ranking. |

All arms use the original own, tail and shared tiers, the original empty-read pass and retry predicate on the rows consulted, the native ladder on a form miss, and the native EOS and exhaustion checks. An already eligible EOS may be read by any native entry kind, with the usual rules for resolving its source. Each subsequent decision again uses the original promoted forms. Every pass gets its own guard. An incidental period, failed copy, or cap at the copied period leaves the next form lookup untouched.

## Replay

Use a private copy of the earlier Wick writer source at `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-value-release/source`. Its `crates/uor-r4-discrete/src/conjunction.rs` has SHA-256 `add55ff80760abd4498b370bf70baeeae5df05535e018ad325ebb30d8f997921`. Place this directory under `docs/labs/question-causal-state/remaining-form` in the copy.

```sh
p=docs/labs/question-causal-state/remaining-form
patch --fuzz=0 -p1 < "$p/native.patch"
cp "$p/persistent_cursor_diagnostic.rs" "$p/remaining_form.rs" crates/uor-r4-discrete/src/
export CARGO_TARGET_DIR="$OWNED_RUN/target"
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml remaining_state -- --nocapture
cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
"$CARGO_TARGET_DIR/release/remaining-form-trace" "$D11" predict writer-input.json > predictions.json
jq --slurpfile old previous-predictions.json -f "$p/verify-baseline.jq" predictions.json
```

The D11 artifact and reader SHA-256 checks and the input parser are inherited from the release writer. A row contains its opaque ID, the job or home role, prompt IDs, independently captured ordinary reply, and the original job entry address where applicable. All job rows use three arms. Home-role rows use the ordinary promoted form path because they supply no job-copy entry.

The output retains `id`, `prompt`, and the full arm objects `baseline`, `nothing`, and `home`. It includes the 23 native words for each actual proposal and emission, all discarded and retained passes, and the exhaustion and release fields. Each pass adds a nullable `form_lookup`. The guarded lookup records both cursors, the actual token ahead, history words, active form IDs, whether form 1553 was already in the original forms, empty/missed-read state, every consulted row key, its present live slots, the winning entry and source, and whether the result used a form, the ladder or exhaustion. Agreement reads have their own stage labels. The row slot status describes eligibility to win before ranking. Agreement and explanation preserve the native source-read thresholds.

The controlled fixture uses the same prompt, copied stream, history address, cursor, and token ahead in all three arms. The ordinary row prefers a stronger continuation entry while an eligible native EOS remains under that same key. A separate home-form row answers at those coordinates. A later home-form row competes with the original job form to verify that the original list resumes. A second fixture uses a non-EOS ordinary entry, an EOS below threshold, a missing home row and a real suffix-ladder entry to test the guarded misses and subsequent form restoration.
