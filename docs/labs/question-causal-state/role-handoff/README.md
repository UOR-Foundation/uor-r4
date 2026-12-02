# Role eligibility and source-backed home-to-job release

The [ORDER](../../../loop/tasks/m2-train-grounded-replies/codex-rolehandoff22/ORDER.md) tests the Wick integer diagnostic writer built from the [sealed first-role writer](../first-role/README.md). It uses the same dispatch schema, fixed D11 artifact, current-user role recognizer, source-finish policy, selective retry and 48-token cap. Each pass starts from the prompt with fresh history and runs through its emitted EOS, exhaustion or the cap.

| Mode | Opening eligibility | Action after a verified initial home period |
|---|---|---|
| `first-stored` | Both original forms, using the frozen inferred order | Existing writer path |
| `role-eligible` | Inferred role alone, both forms on abstention | Existing writer path |
| `home-handoff` | Both original forms, using the frozen inferred order | Live job lookup |
| `role-handoff` | Inferred role alone, both forms on abstention | Live job lookup |
| `handoff-home` | Supplied home through its original stored form | Live job lookup |
| `handoff-wrong` | Supplied home through its original stored form | Same-token wrong-address attempt at entry |
| `handoff-key` | Inferred role alone, both forms on abstention | Live job lookup, then exact original job row on miss |
| `handoff-bad-key` | Inferred role alone, both forms on abstention | Live job lookup, then reject the original home row by role on miss |

The index-zero eligibility diagnostic selects among stored D11 forms and retains the two original placements and their counts. A handoff starts only when the emitted tape begins with the three home-opener tokens. The supplied source must be the exact home address under the current-user fence and the home relation, and there must be a physical source period before the turn boundary. The native `Entry::Next` operator reads the span one address at a time. After entry, each read requires the previous emitted source to match the incoming and lookup cursors. The released lookup therefore sees the actual copied period at the actual cursor. A literal job opener must win from the eligible stored job form and emit before its remaining constituents can authorize job entry. The same source rules authenticate the original job address in the earlier user turn and continue its copy through the physical period.

The original-row controls record an owned `HeldKey` by running the native selector at index zero on the physical prompt. At release, a live miss may cause an exact-row reread through the same selector, with the decoder history, tokens and period cursor held in the live `Place`. Native counts and entry fields come from the immutable D11 row. A reciprocal home handle fails the pending job form check before reread. A retained candidate must match its original named read and address. The third-sentence and source-finish paths continue through the existing job carry and third-period restore.

Each pass exposes `.first_role.lookup.placements` and `.first_role.lookup.state_lookup` for stored row evidence and opening selection. `.role_handoff` records entry attempts, contiguous `home_reads` and `job_reads`, and their physical periods, plus the actual release and terminal state. Read receipts bind emitted index, token, source, entry cursor, incoming cursor and lookup cursor. `.role_handoff.release.lookup` is the live query. `release.ladder` records what the native fallback named after a live miss, and `release.job_selected` requires the actual emitted job literal to equal the selected stored read. `.role_handoff.key_recovery` contains the original `origin` query, exact `identity`, optional `reread` at release and `consumed_token`. The ordinary indexed `.steps` bind these events to the emitted tape.

## Wick build and calibration

Apply [writer.patch](writer.patch) to a verified copy of the first-role source and install [role_handoff.rs](role_handoff.rs) as `crates/uor-r4-discrete/src/role_handoff.rs`. Build on Wick from the copied source root.

```sh
CARGO_TARGET_DIR="$WRITER/target" cargo build --release --offline --locked \
  --manifest-path docs/labs/question-causal-state/direct-retry/Cargo.toml
CARGO_TARGET_DIR="$WRITER/test-target" cargo test --release --offline --locked \
  -p uor-r4-reader-runtime
"$WRITER/calibrate-wick.sh" "$WRITER" "$PREVIOUS_WRITER"
"$WRITER/seal-wick.sh" "$WRITER" "$PREVIOUS_WRITER"
```

[calibrate-wick.sh](calibrate-wick.sh) replays the seven predecessor arms byte for byte. [verify-calibration.jq](verify-calibration.jq) checks the addressed spans, stored rows, same-token wrong-address suppression, recorded release and retained job-path parity against the sealed historical prompts. The historical supplied-home control reaches the home period and live job miss on all 256 rows, with zero selected second-job openers. The same-token control selects the original job source as the rival on all 256 rows and rejects it before a home read or release. The finite reader fixture exercises the second-job copy with an available live row and with a saved original row after a live miss, plus live miss, wrong source and wrong-role row controls. Fixture rows exist only in the unit test. [seal-wick.sh](seal-wick.sh) checks the source delta, reverse patch, inherited tables, earlier lookup evidence and candidate digests.

All 109 reader-runtime tests passed. The final candidate was sealed at `2026-11-22T23:33:33Z` under `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-role-handoff/writer`.

| Item | SHA-256 |
|---|---|
| Candidate manifest | `0f912a28c73a1601147f72ef322e7af7976eebbd91c1c5be0a7c19ad37fb0046` |
| Source manifest | `cd557303717ba275ab7e0ea1aa91277528b99b206d4aaf4041bd3a58d8927c50` |
| Historical calibration manifest | `b1959c25ad7f0f8d2a11e4f8bff0bfa2f8d23ff85b6034fd18c01c448fa0c9b0` |
| Executable | `1f1579785b330a57a9cfe26d94182e541faf77518a87d68f14b8e2ecbade9429` |
