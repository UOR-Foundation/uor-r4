# Static D24 candidate admission and copy capacity

This TRAIN corpus audit re-encodes each blind one-user protocol-2 opening and checks that the original token sequence matches the detached grade. It puts only that blind prefix and its literal user range into the stock [ordered role enumerator](../../../../../../crates/uor-r4-integer/src/ordered_role.rs). The audit checks the resulting candidate endpoints against each detached occurrence and counts exact matches, candidates with the same start but a different end, and starts with no candidate. Conflict and corrective focal occurrences have their own truth categories. Candidates for incidental, excluded and ambiguous mentions are still counted. A candidate denotes enumeration before role selection.

The input site table is the original seed-1 D24 export from [panel/main.rs](../../codex-24/panel/main.rs). The D24 panel tool checked the paired D11 SHA-256 before exporting its 4,096 packed root and word-class records. This audit verifies the complete exported file against the [seed-1 manifest](../../codex-24/panel/seed1.sha256), reads those exact records and supplies them to `RoleSites::new`. The measurement uses the released metadata export and makes no new claim about loading the complete D11 carrier.

The source-cap denominator consists of the detached grader's complete eligible original values. The output shows exact original token lengths and the number within each of 7, 8 and 9 tokens. The stock [copy cursor](../../../../../../crates/uor-r4-integer/src/discrete_d11.rs) has a capacity of eight and handles its cap before inspecting the next delimiter. A separate count checks whether the original stop IDs would end a value at exactly its gold end when started at the gold onset. An eight-token value fits the slot budget but reaches the cap before the cursor observes a delimiter. This is a static eligibility check. The tool calls neither the role predictor nor the writer.

Build on Wick with the pinned source checkout and the standalone Cargo lock. Set `CARGO_TARGET_DIR` to private Wick scratch. The compact receipt contains only counts and SHA-256 identities.

```sh
cargo build --locked --offline --release --manifest-path /path/to/admission/Cargo.toml
"$CARGO_TARGET_DIR/release/audit-role-admission" \
  /path/to/tokenizer.json \
  /home/callard/uor-codex/20261119-clause-role-24/observations-custody/readback/panel/tables.bin \
  /path/to/original-panel \
  PANEL_RECEIPT_SHA256
```
