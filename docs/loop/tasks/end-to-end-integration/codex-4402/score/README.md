# [codex] Grading ordinary replies and reference-prefix proposals

Use the SHA-pinned cold and teacher release records. Verify the completed
capture manifests before invoking this standalone Rust grader. It checks the
schema and digest lineage, reconstructs the ordinary role prefix, checks the
actual token and byte sequence and terminal rule, and requires complete
agreement of ordinary and physical captures. The release binds the blind
projection, while the separate teacher release binds the truth. Keep full
captures and truth private.

```sh
v4-natural-reply-score TOKENIZER PROJECTION TRUTH COLD_RELEASE COLD_SHA \
  TEACHER_RELEASE TEACHER_SHA ORDINARY_ROOT PHYSICAL_ROOT TEACHER_ROOT
```

An ordinary answer is exact when every original ID and its terminal EOS match.
An exact pair requires both sides to match their respective references. The
grader evaluates the original and exchanged answer assignments separately.
Offsets are zero based and include the EOS boundary and missing tokens. A
natural early EOS requires every preceding emitted ID to match the reference
and the reference to require more lexical IDs. Any emitted EOS after an error
counts separately. Arrival at the expected terminal boundary is reported as the
sum of correct EOS and extra lexical proposals after the full correct prefix.
An exact decoded span without its terminal EOS never passes.

Each reference-prefix path measures the top lexical proposal at the opening
and each later step, including the subset whose true target ID never occurs
anywhere in the original prompt. It also counts EOS proposals on authentic
lexical targets and on the authentic terminal target. The grader independently
recomputes ID occurrence from the original prompt and checks the teacher and
free-running proposal whenever they share the same causal prefix. A reference
prefix supplies already-correct IDs and therefore measures local continuation
and terminal choice under teacher conditioning. Only ordinary capture
measures what a client writes end to end.
