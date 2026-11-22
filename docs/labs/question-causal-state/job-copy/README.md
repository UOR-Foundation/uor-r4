# Persistent original-user job-value serving diagnostic

The isolated writer compares the #4163 one-advance intervention to a persistent copy through the first period of the same authenticated original-user value. Both arms use the sealed D11 reader, the existing original-user entry and repeated-read guard, and the same one-step advance from physical address 11 to 12. The decision index varies with the generated prefix.

```sh
job-copy-writer ARTIFACT nothing|home advance|persistent INPUT
```

The packet uses the #4163 home-writer schema. It contains the two form IDs and the row IDs, roles, prompt token IDs, ordinary reply token IDs, and optional job and home entry addresses. The writer replays the ordinary reply before either intervention. Completion state is a CLI argument applied to every row. The writer has no intent or evaluator inputs.

Apply `native.patch` to a verified copy of the #4163 writer source tree and install `job_copy.rs` under `crates/uor-r4-discrete/src/`. Build with `cargo build --locked --release --manifest-path docs/labs/question-causal-state/job-copy/Cargo.toml`. Run the reader-runtime tests with its own manifest.

Only the persistent arm records `job_copy` when the common guard supplies the original-user successor. The record contains the decision index, first source, period source, and the initial advance plus each committed read. A copy continuation requires the previous emission's action, five typed-entry words, token and physical source to agree with the live tape and both native decision cursors. The existing integer `Entry::Next` reads at most through the original first period. The period is copied as token 16 and the release records its emission index. The next decision uses the ordinary writer and completion lookup with normal cursor/history updates. The observation records that next step or exhaustion if available. A missing release is retained as a null field.

The writer retains the preceding `job_advance` observation and its action `job_value_advance` with raw kind 7. Later reads use `job_value_copy` with raw kind 8. The observation is scoped to the isolated frozen diagnostic. It makes no training, artifact-format, or optimizer changes.

`calibrate-wick.sh WRITER_ROOT PRIOR_RUN_ROOT` checks the sealed #4163 rows on both completion states, including raw predecessor parity after deleting `job_copy`, exact `present` and `now` replay, original-source monotonic copy through one period, ordinary post-release lookup, and an off-boundary row. Unit controls vary the token IDs and value length and check a same-ID wrong source, stale cursor, early or invalid period, EOS, and an exclusive boundary. Labels enter only the post-run calibration verifier.
