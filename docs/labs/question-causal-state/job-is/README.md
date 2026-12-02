# Repeated job form serving diagnostic

Build the standalone writer against the sealed #4159 pointer-role source on
Wick. Apply `native.patch` from that source root, copy `job_is.rs` into
`crates/uor-r4-discrete/src/`, and place this directory at
`docs/labs/question-causal-state/job-is/` in that source tree.

```sh
CARGO_TARGET_DIR=target/job-is cargo build --release --locked \
  --manifest-path docs/labs/question-causal-state/job-is/Cargo.toml
target/job-is/release/job-is-writer ARTIFACT nothing|home native|successor|literal INPUT
```

`INPUT` is the existing strict pointer-role writer packet. It contains each
prompt, verified ordinary token reply, role and applicable prompt source
addresses. The writer replays the ordinary reply for input identity and uses
the same D11 artifact and reader hashes as #4159. Reference answers and
desired continuation words are absent from this interface.

All modes preserve the #4159 assistant-source intervention. The next
form-only lookup is eligible only when adjacent to the recorded #4159
emission. The actual winning bound slot must have emitted the live token at
the authenticated first-sentence job address. The new decision, the live
cursor and the completed reply prefix must prove the same address and
repeated onset. The successor mode invokes the native integer `Entry::Next`
operator with a lookup bound at the first completed sentence's period.
The literal mode uses the qualifying held “ is” entry in the real selected
form row and passes its own source-less value through the writer. The
literal does not inherit same-token source metadata from the normal winner.
These are single-step diagnostic supplies. The next lookup consumes the
emitted cursor and history through the existing transition.

Each pass retains the predecessor fields and adds `job_is.mode` and
`job_is.event`. The event contains its lookup index, incoming and lookup
cursor, authenticated job source and token, resolved successor address and
token, normal competitor, eligible literal, supplied read, and status.
Resolved row candidates include physical slot and native rank when available.
The supplied successor has a null slot and rank and a diagnostic raw kind of
5 with the native Next entry fields. The literal records its held row and
physical entry. The raw proposal remains the normal lookup in either arm.

The historical calibration checks exact native parity with #4159 after
removing only `job_is`, raw prefix equality between matched passes, the
actual replaced word and provenance, downstream cursor, and unchanged
off-boundary writer outputs. Genuine downstream divergences can add or
remove the retained empty-read retry. Extra or removed retries are recorded
separately from same-pass comparisons. The finite runtime tests check the
successor against a changed live tape token, a wrong same-token address, an
off-boundary decision, and held literal provenance.
