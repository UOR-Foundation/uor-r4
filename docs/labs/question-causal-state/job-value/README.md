# First repeated job value serving diagnostic

Build against the sealed job-is writer source from #4160 on Wick. Place this
directory under `docs/labs/question-causal-state/job-value/`, apply
`native.patch` from the source root, and copy `job_value.rs` into
`crates/uor-r4-discrete/src/`.

```sh
CARGO_TARGET_DIR=target/job-value cargo build --release --locked \
  --manifest-path docs/labs/question-causal-state/job-value/Cargo.toml
target/job-value/release/job-value-writer ARTIFACT nothing|home native|assistant|user INPUT
```

The strict predecessor packet provides role, prompt, ordinary reply and
physical entry addresses. The writer replays the ordinary reply for input
identity and binds the same D11 and reader hashes. Every arm keeps the
predecessor's authenticated assistant job and successor is emissions.

The first lookup after the actual supplied is emission verifies the live
cursor, both job openers and the sentence boundary. The assistant arm
supplies one integer Next read from the first emitted sentence. The user arm
reads at the original user's declaration entry after verifying the
protocol's first-user fact prefix, first assistant role boundary and the
earlier contiguous copy through its period. The internal Next operator uses
the address immediately before the authenticated user entry as its read cursor.
The generated trace still records the real incoming is cursor. A missing
read leaves ordinary selection in place.

Each pass keeps `job_is` and adds `job_value` with mode and an optional
event. The event records the source candidates, proposal, supplied read,
actual emitted step and the next lookup or exhaustion. Kind 6 marks the
single diagnostic emission. The ordinary transition consumes its emitted
cursor immediately afterward.

`calibrate-wick.sh` checks the sealed historical panel under both completion
states, full native JSON parity after stripping only `job_value`,
off-boundary parity and matched-pass prefix and cursor provenance. The
runtime tests cover changed physical values, same-ID role swaps, a missing
copy witness and an off-boundary decision.
