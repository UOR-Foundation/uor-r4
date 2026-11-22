# Value entry and persistent advance retry diagnostic

This standalone Wick writer extends the sealed #4165 writer and reads the same D11 artifact. It uses the frozen persistent copy, authenticated `is` witness, home-completion control and selective retry. The added verifier runs after each physical pass and before the existing retry decision. The returned reply is the actual retained pass.

```sh
copy-evidence-writer ARTIFACT nothing|home baseline|entry|advance|both|wrong|stale INPUT
```

`INPUT` uses the strict #4165 packet with row IDs, form and role IDs, physical prompt tape, stock reply words and user job and home entry addresses. The model replays each stock reply before comparing the six policies. The retry verifier receives the model's actual pass tape, form order, step words, cursors and native miss records.

- **Entry** binds one own form-1223, form-index-0, rank-0 slot-0 `pointer_stand` miss with raw entry `[2,0,2,0,1085]`. It verifies role and bounds on the original user declaration, the first live assistant copy through its period, the physical repeated assistant `job` and `is` addresses, and the live user value-entry read. It checks that the miss and the native proposal share the same selected-row or empty-read cohort.
- **Advance** verifies the initial native reread and every physical successor through the original user period. Each step binds the incoming and lookup cursor, raw source, emitted word and actual tape word. The persistent copy must record release at that period, and any following emitted step must receive its physical cursor. Each advance can resolve a shared form-1223, form-index-0, rank-0 slot-0 `pointer_stand` miss with raw entry `[2,7,4,0,268]` at that exact verified index if the native selected-row proposal and the miss describe the same cohort. The frozen initial advance is bounded strictly before the period, so a one-word value can supply entry evidence and has no advance chain.
- **Wrong** presents the same value token at the earlier live assistant address and supplies valid advance evidence. **Stale** supplies valid entry evidence and presents each advance's preceding cursor address, starting at the original user `is` address and carrying through the actual period.
- **Baseline** withholds both new witnesses. Every other unresolved ordinal remains eligible for retry in every arm.

`.baseline.passes[].copy_evidence` records the policy, optional entry, verified advance records including the period, original period source and final unresolved ordinals. Each record carries the actual read source, word and incoming cursor, the presented source, word and cursor, outcome and zero-based candidate miss ordinal when unique. Accepted records set `entry_alternative` or `advance_alternative` on that miss. The inherited `is_witness.retry_event_ordinals` is the snapshot immediately after authenticating `is`. The new `copy_evidence.retry_event_ordinals` is the set used by the actual retry decision in this diagnostic.

## Restore and calibrate

Start with the sealed #4165 writer tree. Verify its `source-and-binary.sha256` and `source-tree.sha256` before copying the source to a new writer root. Place this lab directory at the same path inside the copy. From the copied source root run the following, with an absolute isolated target.

```sh
lab=docs/labs/question-causal-state/copy-evidence
prior=docs/labs/question-causal-state/is-witness
cp "$prior/Cargo.toml" "$prior/Cargo.lock" "$prior/main.rs" "$lab/"
git apply --check "$lab/native.patch" "$lab/writer.patch"
git apply "$lab/native.patch" "$lab/writer.patch"
install -m 644 "$lab/copy_evidence.rs" crates/uor-r4-discrete/src/copy_evidence.rs
CARGO_TARGET_DIR=/absolute/writer/target cargo build --locked --release --manifest-path "$lab/Cargo.toml"
CARGO_TARGET_DIR=/absolute/writer/target cargo test --locked --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
"$lab/calibrate-wick.sh" /absolute/writer /absolute/sealed-4165-run
```

The calibration verifies the sealed #4165 fresh results as historical input and both supplied completion states. It compares baseline output byte for byte after removing the added observation and checks complete physical pass parity on every executed pass, both corruption controls, exact retry accounting, and the inherited off-role control. Finite runtime tests also check a malformed physical read and release lineage, candidate binding and selective retry with sole and multiple misses.
