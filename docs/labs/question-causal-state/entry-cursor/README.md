# Repeated value-entry cursor

This Wick diagnostic builds on the sealed [#4166 writer](../copy-evidence/README.md). Both modes use the existing authenticated `is` witness, both copy-evidence predicates, selective retry, the supplied completion state and the same D11 artifact. Both replay the ordinary reply from each input row before running the diagnostic.

```sh
entry-cursor-writer ARTIFACT nothing|home baseline|direct INPUT
```

In direct mode the writer installs the cursor immediately after recording the actual `job_value_user` emission and before advancing history or asking for the next native proposal. The entry is the typed `Entry::Next` from the original user declaration. The handoff checks the emitted kind 6, entry fields, token and physical address, the incoming and lookup cursors, and the preceding kind 5 `job_is_successor` action and its raw Next fields and physical address. It checks the repeated opener at a sentence boundary, the live first reply's copied value and its period, and the original declaration's role, bounds and first period. The bounded value excludes BOS, EOS, newline and internal periods. The check uses only the live tape, the handled source address and the actual pass steps.

The armed cursor can read its next physical address regardless of the native proposal. Step arbitration preserves the frozen advance where it already qualifies, with its original kind 7, native proposal and evidence receipts. Otherwise the direct cursor supplies the successor using the existing persistent `Entry::Next` operation, with kind 8 and action `job_value_copy`, through the original user period. The same checks reject stale cursor state and discontinuous or rival addresses. The cursor releases on the physical period and the following lookup receives that address as its incoming cursor. The existing advance verifier can only recognize the frozen native-reread path. Direct copy evidence remains visible through the emission trace, while unresolved misses still follow the ordinary selective retry decision.

On a direct path, `.baseline.passes[].job_copy` records `mode: "direct"`, `arm_index` at the repeated value entry, `first_source` at its original user address, `period_source` and the contiguous `reads` beginning with that entry. Each read records the actual output index, raw entry words, address and token. The record includes the physical period `release` and the subsequent `next_lookup` or `next_exhaustion`. A naturally eligible frozen advance retains its complete `mode: "persistent"` record. The unarmed baseline keeps the #4166 output schema.

## Restore and calibrate

Verify the #4166 writer's `source-and-binary.sha256` and `source-tree.sha256`, then copy its source into an isolated writer root. Place this lab directory at the same relative path inside that source tree. From the copied source root run the commands below on Wick with an absolute isolated target.

```sh
lab=docs/labs/question-causal-state/entry-cursor
predecessor=docs/labs/question-causal-state/copy-evidence
cp "$predecessor"/{Cargo.toml,Cargo.lock,main.rs} "$lab/"
git apply --check "$lab/native.patch" "$lab/writer.patch"
git apply "$lab/native.patch" "$lab/writer.patch"
CARGO_TARGET_DIR=/absolute/writer/target cargo build --locked --release --manifest-path "$lab/Cargo.toml"
CARGO_TARGET_DIR=/absolute/writer/target cargo test --locked --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
"$lab/calibrate-wick.sh" /absolute/writer /absolute/sealed-4166-run
```

The calibration compares complete baseline traces byte for byte with #4166 in both supplied states and both modes against the inherited off-role control. It checks historical job rows, the pre-handoff trace, integer address and token succession, release and following lookup, and exact selective retry accounting. Runtime tests include the same token in the wrong role, the wrong predecessor address, a stale cursor, an early or shifted period and a one-token value.
