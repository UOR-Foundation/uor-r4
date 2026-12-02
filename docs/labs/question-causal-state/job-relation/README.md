# The successor to the recovered job opening

This [ORDER](../../../loop/tasks/m2-train-grounded-replies/codex-jobrelation22/ORDER.md) extends the [sealed role-handoff writer](../role-handoff/README.md). All four arms use the same D11 bytes, opening eligibility, verified home copy, saved original job opener, direct retry policy and 48-token limit. The three relation arms intervene at the immediate successor to a second-sentence job opening that the decoder actually consumed from the saved original row.

| CLI mode | Action at that step |
| --- | --- |
| `handoff-key` | Replay the frozen role-handoff writer. |
| `relation-veto` | When the native winning entry is a pointer to the physical final question word, exclude pointers resolving to that address at this step. The existing slot ranks, own/shared tiers and fallback ladder select from the remaining candidates. Exhaustion follows the existing path if none resolves. |
| `relation-source` | Read the original user declaration's `job` through `Entry::Next` at the address two positions before its supplied job value. The original declaration verifier checks `job is`, the turn fence and a physical period. The incumbent addressed copy follows through `is`, the value and the period. |
| `relation-wrong` | Propose a different actual prompt position with the same `job` token ID through `Entry::Next`. The original verifier rejects an address mismatch. Native selection remains eligible. If the prompt has no distinct rival, the attempt records `rival_unavailable`. |

The veto derives the question address from the current user turn ending immediately before the assistant marker. It triggers on the winning pointer's source, so an equal token ID elsewhere does not activate it. The source arm validates provenance before emitting. The first copy rebases the cursor to the verified relation, then each next read checks that the incoming and lookup cursors both match the previous physical source. The inherited `job_entry` receipt is created at the actual first value emission, two steps after the relation event. The second-job period returns control to the existing carry and third-period restore.

Each relation-arm pass has a `.role_handoff.relation.event` when it reaches the saved-opening boundary. It binds the index, incoming and lookup cursors, physical question address, native unmodified proposal, rejected read, active native selection and actual emitted read. The source arms also record the candidate's `Entry::Next` address and cursor, trusted relation and value addresses, and the fence's physical period. The ordinary indexed `.steps`, `.role_handoff.job_reads` and `.role_handoff.job_period` record the actual copy. `role_job_copy` uses step kind 9 and the existing native `Entry::Next` encoding. A missing native selection and emitted read at the veto index can bind to the pass's `.exhaustion`.

## Wick reconstruction and historical calibration

Verify the [predecessor](../role-handoff/README.md)'s candidate and source manifests, copy its source into a new writer directory, then apply [writer.patch](writer.patch) and install [job_relation.rs](job_relation.rs) as `crates/uor-r4-discrete/src/job_relation.rs`. The patch includes the finite reader fixture.

```sh
CARGO_TARGET_DIR="$WRITER/target" cargo build --release --offline --locked \
  --manifest-path docs/labs/question-causal-state/direct-retry/Cargo.toml
CARGO_TARGET_DIR="$WRITER/test-target" cargo test --release --offline --locked \
  -p uor-r4-reader-runtime
"$WRITER/target/release/direct-retry-writer" "$D11" relation-source both "$INPUT"
```

[calibrate-wick.sh](calibrate-wick.sh) reads only the historical #4179 input. It compares `handoff-key` stdout byte for byte with the sealed raw output and runs [verify-calibration.jq](verify-calibration.jq) over the three relation arms. [seal-wick.sh](seal-wick.sh) verifies the source-manifest delta, reverse patch, inherited tables and receipts. All 110 Wick reader-runtime tests passed, including a finite alternative pointer, pair-ladder fallback, exhaustion, source fence failure, same-ID wrong address, and live-opening gate control.

The historical input had 320 rows. Its 144 initial attempts that consumed the saved job opening selected the native literal `job` after the veto. All 144 subsequently emitted the authenticated original job period and finished without retry. The source arm emitted the original relation and complete job span on 144 initial and 144 retry attempts. After the second-job period, each eligible group emitted 72 EOS tokens and 72 home openers, so this calibration observed zero third-job openings. The 288 eligible wrong-arm attempts had no distinct same-ID `job` token at any prompt coordinate and matched the frozen arm after removing the diagnostic fields. The distinct-address rejection executed in the finite fixture.

The first calibration verifier selected pass objects incorrectly and reported no eligible rows. Its logs and raw outputs remain under `calibration-instrument-v1`. The corrected verifier checked the same historical input. The final build reproduced all four passing calibration outputs byte for byte.

The candidate was sealed at `2026-11-23T00:01:39Z` under `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-job-relation/writer` on Wick.

| Item | SHA-256 |
| --- | --- |
| Candidate manifest | `5af971539b0a3442da6ede150a7ac762674aa240624f322bc60f6c0fe3c5ec4e` |
| Source manifest | `0336bbeb2bfafd8603d6d89ecb01b9170db6eb605fa03ff6525e87d13a4f4e97` |
| Historical calibration manifest | `e675a1c3c38bea1e5c13fdff7762d92dea34f108ace6924c1af383953920b5f8` |
| Executable | `1553d553cca49f0724a1a2810a8a56b1e74fd826e2074d9962b010b7368f5113` |
| D11 | `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302` |
