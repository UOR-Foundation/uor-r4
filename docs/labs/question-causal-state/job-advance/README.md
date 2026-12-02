# Original-user job-value advance diagnostic

The writer runs the frozen D11 reader with the original-user entry from #4162 in both arms. It replays the ordinary reply from each packet row before running the cursor diagnostic. This directory contains an isolated writer and a patch against the sealed job-value writer source. Apply the patch only to a copy of that source and install `job_advance.rs` at `crates/uor-r4-discrete/src/job_advance.rs`.

```text
job-advance-writer ARTIFACT nothing|home native|advance INPUT
```

The packet is the #4162 home-writer input schema with the two form IDs and row IDs, roles, prompt token IDs, ordinary reply token IDs and optional job and home entry addresses. The reader verifies the job fact against the original user turn and the initial copied span. A prior recorded original-user read must have been emitted at the same physical address, with the same token and typed read, on the immediately preceding decision. An advance also requires that the native proposal remains the actual selection and that the incoming and lookup cursors both point to this address. The existing integer `Entry::Next` reads the live tape with the exclusive value-span boundary. The writer uses neither the prompt ending nor a grading reference to decide eligibility.

Both arms record `job_advance` on every pass. A null event means the target decision was absent or the preceding emission failed authentication. A non-null event identifies the native proposal and records the bounded successor, supplied read, emitted step and following lookup or exhaustion if present. The native arm only records observations. The advance arm supplies the successor once per pass on an authenticated native reread. It records action `job_value_advance` with raw kind 7 while preserving the raw native proposal. Future decisions use the ordinary reader and retry machinery with the cursor from the emitted read.

`calibrate-wick.sh WRITER_ROOT PRIOR_RUN_ROOT` checks the sealed #4162 panel. It verifies exact predecessor replay after removing the new observation, complete two-arm parity on `present` and `now` rows, the targeted physical source transition on `job` rows, and an off-boundary control. The evaluator joins the historical ending labels only after both writer outputs are produced. Reader-runtime tests exercise a changed live successor, an identical first-token ID from the wrong source, a stale incoming cursor and the exclusive span boundary.
