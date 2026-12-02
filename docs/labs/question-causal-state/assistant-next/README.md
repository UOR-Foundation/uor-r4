# Authenticated assistant successor

This Wick-local serving diagnostic extends the patched #4154 writer from
`post-job-key-swap/native.patch`. Its dispatch uses the same strict JSON
schema and 48-token cap. `nothing` and `home` are the two fixed third-period
policies. Both arms use the passing key at the first authenticated job
release, for either of the known history addresses. The writer receives
neither wording classes nor answer references.

The `native` arm observes the native decision immediately after the addressed
opener. The `next` arm uses `Entry::Next` at that decision if the selected and
realized opener, its raw token, its source, and the live cursor agree with
the first token of the preceding assistant turn. The candidate must stay
within that turn. Native EOS takes precedence. A native lookup and ladder
miss can still realize the candidate. The ordinary writer receives the
resulting token and cursor and chooses every subsequent token.

Each pass includes `assistant_next` with the successor and, if reached, the
following decision. Each decision gives the opener and turn addresses,
incoming and lookup cursors, native proposal or exhaustion, candidate and
realized token/source, and whether the diagnostic realized Next. A realized
Next step has `kind=4`, `action="assistant_next"`, and the native Next entry.
An exhausted proposal has null `proposal_raw`, `stock_source`, and
`stock_token`; a true EOS remains an ordinary native proposal.

Provision a separate source copy on Wick from the exact already patched
#4154 writer checkout, then stage this package and build using a fresh target
directory.

```sh
p=docs/labs/question-causal-state/assistant-next
cp "$p/assistant_next.rs" crates/uor-r4-discrete/src/assistant_next.rs
patch --fuzz=0 -p1 < "$p/native.patch"
cargo test --release --locked --offline -p uor-r4-reader-runtime
cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
"$CARGO_TARGET_DIR/release/assistant-next" "$D11" "$STATE" "$MODE" "$INPUT" > "$TRACE"
```

`calibrate-wick.sh WRITER_ROOT KEY_SWAP_ROOT D11` replays both #4154 sealed
arms from the prior executable on all historical rows, selects the comparator
by its observed key, and compares the fixed-key native output byte-for-byte
after canonical JSON ordering, mode renaming and removal of the new decision
trace. It also checks paired through-opener parity and each realized Next
read on the historical packet. The finite runtime suite varies the read
token and exercises EOS precedence, exhaustion, no repeated Next, wrong
source/ID/cursors, duplicate turn delimiters, and turn-end boundaries.
