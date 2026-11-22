# Reciprocal post-job history key diagnostic

This serves the frozen integer D11 reader on Wick using the predecessor's
strict dispatch input. The third-period state is constant for a complete run
and the fourth-home policy is combined. The two historical keys are fixed
eight-word integer addresses. The writer selects the reciprocal by exact
address equality on the actual lookup and receives the same fields as the
predecessor writer.

The intervention uses the first lookup after the first emitted job period on
each realized pass. The body and period must be emitted by the original job
entry latch and contiguous continuation. The gate checks both the attempted
and emitted addresses and the original prompt IDs. A reset for the empty-read
retry constructs an independent trace. Native uses the ordinary address,
explicit identity supplies the same address via the override, and swap
supplies the reciprocal address for the two known keys. The override is an
optional argument to the held-row lookup. The native history, tail computation,
cursor, row forms, empty pass, and resolution functions are preserved.

Each observed boundary retains the predecessor trace, including the proposal
and emitted source and token and the selected row when a held row wins.
`post_job.key_swap` records the mode, status, native and effective key, and
whether the key changed. The selector and inventory use the effective key.
The global history is the physical global key. The actual winner's key is
under `post_job.selector.winner.history`. Tail rows retain their wildcard
history. A copied boundary with a different history is `unknown` and uses
its native key. An observed predecessor boundary without an authenticated
original copy is `uncopied`. A pass with no boundary observation is unreached.

From a separate copy of the predecessor's already patched trace source on Wick,
place this package under `docs/labs/question-causal-state/post-job-key-swap` and
build it into a new output directory.

```sh
p=docs/labs/question-causal-state/post-job-key-swap
patch --fuzz=0 -p1 < "$p/native.patch"
cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
"$CARGO_TARGET_DIR/release/post-job-key-swap" "$D11" "$STATE" "$MODE" "$INPUT" > "$TRACE"
jq -e --arg mode "$MODE" -f "$p/verify-key-trace.jq" "$TRACE"
```

`STATE` is `nothing` or `home`. `MODE` is `native`, `same`, or `swap`.
`calibrate-wick.sh WRITER_ROOT PREDECESSOR_ROOT D11` runs the 128-row
historical packet in both states. It verifies the predecessor replay against
the predecessor raw output and compares the full native and identity JSON
with only `post_job.key_swap` removed. The native runtime suite includes
finite tests for both reciprocal directions, explicit identity, an unknown
key, and refusal to apply after a missing or wrong original copy.
