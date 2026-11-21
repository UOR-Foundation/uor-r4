# Native home value entry

This experiment compares the inherited home-value source address with a one-time rebase to the independently located home fact in the current user turn. It keeps the previous D11 reader, selective retry, promoted forms, the original combined job copy, and all native opening and stop decisions. Every prompt runs the no-supplied-state, nothing and home alternatives under both policies. The dispatch contains the same prior fields plus `home_entry_start`. The address can point to a joint token or a standalone separator at the start of the known user fact. The inference reader is given neither the fact string nor the intended answer.

The guard arms when the actual original job copy emits its period. It then requires three contiguous native emissions matching “ You live in” (IDs 617, 2097 and 315). If the opening deviates, the guard closes for that pass. The first decision after the opening must be a native form winner whose chosen entry is `Next` and whose source equals the incoming lookup cursor plus one. The original lookup, form, row, entry and proposal are recorded in both policies. The rebase policy calls the same `Next` with a transient cursor one position before the supplied address. Only the emitted source and corresponding token can change at this step. The native history and cursor take that actual emission. Later reads and termination use the resulting state through the original reader, including EOS, cap and exhaustion. Each retry starts with an unarmed guard.

`home_entry` records the decision index, copied job-period index, eligibility, rebase status, original incoming and lookup cursors, original and emitted token and source, the supplied source, and the transient replacement cursor when used. The existing native step, proposal, active copy, retry and miss-event fields remain intact. `home_gate` records final guard state, including partial or complete openings that hit the cap before the entry decision. Both are per-pass fields, including for a discarded pass.

## Replay

Apply the patch to a private copy of `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-unresolved-retry/source`. Its `crates/uor-r4-discrete/src/conjunction.rs` hashes to `fb85cc25292032d14554c06018e8c733dd4961a90aa9c93d87e87c168297eb40`. Put this package at `docs/labs/question-causal-state/home-entry` in that copy.

```sh
p=docs/labs/question-causal-state/home-entry
patch --fuzz=0 -p1 < "$p/native.patch"
cp "$p/persistent_cursor_diagnostic.rs" "$p/home_entry.rs" crates/uor-r4-discrete/src/
export CARGO_TARGET_DIR="$OWNED_RUN/target"
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml home_entry_ -- --nocapture
cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
"$CARGO_TARGET_DIR/release/home-entry-trace" "$D11" inherited home-writer-input.json > inherited.json
"$CARGO_TARGET_DIR/release/home-entry-trace" "$D11" rebase home-writer-input.json > rebase.json
jq --slurpfile old previous-selective.json -f "$p/verify-inherited.jq" inherited.json
```

The historical replay uses the old retry capture extended with current-user addresses. The original selective output is the previous run's `results/selective.json` on Wick. The parity check strips only the two added pass fields. `historical-next.jq` binds the old 32 assistant-origin failures to the same original form and `Next` entry, token, address and value offset. The finite controls exercise both distinct and identical token IDs at different addresses, normal successor carry and EOS, a blocked non-`Next` form, a wrong or missing native opening, a cap at a ready guard, and independent guard reset on retry.
