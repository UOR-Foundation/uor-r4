# Evidence before selective retry

This Wick diagnostic starts with the sealed [#4167 direct-handoff writer](../entry-cursor/README.md). It runs the ordinary reader replay for every row, then the same diagnostic writer with the same D11, read and entry controls, direct cursor handoff, supplied completion policy, and original evidence checks. The four modes differ only in which new evidence can resolve an existing miss before the selective retry decision.

```sh
direct-retry-writer ARTIFACT nothing|home baseline|form|advance|both INPUT
```

The historical form-123 miss at output offset 1 is an own-row rank-0, slot-0 pointer failure. The actual winner is a form-9 literal with no source address. In the form arm, the verifier first authenticates the original first-user job declaration and its physical value boundary with `original_user_read`. It then reads the declaration's job-role word with `Entry::Next` from the preceding address. The separate read must support the actual winning literal in the same job opener. The verifier checks the actual held-row cohort, the actual dispatch form indices, the failing pair-bound pointer and the intact native winner. The certificate records the alternate address and the literal's null address separately.

The advance arm authenticates the complete first job copy, the live repeated job boundary, the verified `is` step and the repeated original-user entry. It validates the direct trace and each contiguous raw `Next` with the actual incoming and lookup cursors through the original user's period. It requires the physical release and a following lookup or exhaustion that consumes that period address. For each covered step it checks a unique unresolved form-1223 shared-row pointer miss, reconstructs the actual native context window from every pass prefix and binds the actual native Copy winner and its cohort to the raw proposal and physical tape. The first and empty attempt use distinct missed pointer fields and winner rank checks. The first job and direct advance checks leave every failed pointer trace in place. Evidence only changes the resolution of its accepted event.

Baseline output is byte-identical to #4167 direct. Intervention passes include `direct_retry_evidence` with the enabled policy, alternate form receipt, direct advance receipts and actual unresolved event ordinals. `copy_evidence.retry_event_ordinals` retains the output of the preceding evidence stage. The actual retry still occurs exactly when the first attempt has any unresolved event.

## Restore and calibrate

Verify the #4167 writer's `source-and-binary.sha256` and `source-tree.sha256`, then copy its source into an isolated writer root on Wick. Place this lab directory at the same relative path inside that source tree. From the copied source root, run:

```sh
lab=docs/labs/question-causal-state/direct-retry
predecessor=docs/labs/question-causal-state/entry-cursor
cp "$predecessor"/{Cargo.toml,Cargo.lock,main.rs} "$lab/"
git apply --check "$lab/native.patch" "$lab/writer.patch"
git apply "$lab/native.patch" "$lab/writer.patch"
CARGO_TARGET_DIR=/absolute/writer/target cargo build --locked --release --manifest-path "$lab/Cargo.toml"
CARGO_TARGET_DIR=/absolute/writer/target cargo test --locked --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
"$lab/calibrate-wick.sh" /absolute/writer /absolute/sealed-4167-run
```

Calibration runs all four arms under both fixed completion states on the #4167 panel, the historical replay inherited by #4167, and its off-role control. It compares the baseline to #4167 direct byte for byte. Every candidate pass used in calibration must preserve the corresponding physical pass, original evidence, miss dependency and native selection. The verifier checks accepted evidence against live addresses and candidate ordinals, then compares actual discard, first and retained replies. The native runtime tests include a same-token wrong role/address, token corruption, wrong cohort, a corrupted rolling context floor, stale cursor, wrong or truncated period and a residual event outside the evidence scope.
