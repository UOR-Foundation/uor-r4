# Native lookup after the repeated job period

This Codex diagnostic starts with the sealed #4169 `writer-v2` source and D11 artifact. It preserves the physical direct-handoff writer, both forms of miss evidence, selective retry, original-user entries and all earlier release and carry logic. The four completion arms change their query only at the actual `JobCarry::needs_restore` boundary, after the repeated job period has updated global history. Each pass has its own boundary and can reach it once.

| Arm | Query at the boundary |
|---|---|
| `native` | Frozen promoted forms and neutral eligibility, the same query observed as `original_lookup` in #4169 |
| `ordinary` | Ordinary prompt-derived form IDs in their original order and neutral eligibility |
| `nothing` | #4169 supplied EOS state and existing populated control policy |
| `home` | #4169 supplied home state and existing populated control policy |

The frozen reader obtains ordinary forms from `Asked::read_under` at the initial reply-start address of the actual prompt. The short lexical view starts after the latest EOS within the BOS and context fences and takes at most `FORM_TOKENS` words. The open-form fallback can use the longer EOS-fenced view. Both operate on token tape, including any role-marker tokens inside those slices. Token and class proposals come from the reader's frozen form inventory. Where the sharper read applies, the reader can prefer a class form with a smaller gap. Selection at the restore uses those forms with the live packed reply history and released source cursor. If held rows fail to answer, the unchanged ladder runs on its ordinary rolling token window. The generator advances only from the actual emitted token and source. The retry evidence independently resolves eligible pointer misses at the end of each pass.

The writer accepts the strict #4169 input schema. `ordinary_reply` is a frozen reader replay recorded during capture and is checked for equality rather than passed to the restore query. Pair labels, intended completion state and reference replies stay with grading. Keep `both` fixed for all four comparison arms. Assign the correct and crossed states during grading, using the two supplied outputs from the same input.

```sh
direct-retry-writer ARTIFACT native|ordinary|nothing|home both INPUT
```

Each reached neutral pivot adds `third_period.native_read` with the physical reply-start index and lexical token slices, token/class/open proposals, ordinary/promoted/effective form order, held-row inventory and proposal, and ladder rows and selection when attempted. `third_period.original_lookup` holds the resolver's actually visited keys and slots, packed history, cursor, held winner and outcome. `actual_token` and `actual_source` agree with the same indexed physical step. The preceding raw step shows the period release, and the subsequent step or exhaustion shows the continuation after the decision. The pass contains the miss dependencies, evidence receipts, retry disposition and full raw steps. EOS is recorded as an emitted token. No neutral pivot is recorded for a pass that never reaches restore.

## Rebuild and historical calibration on Wick

Verify the previous writer's `source-and-binary.sha256` and `source-tree.sha256`, then copy its source into an isolated writer root. Use absolute paths for `OWNED_WRITER`, `SEALED_4169` and `RECIPE`.

```sh
cd "$OWNED_WRITER/source"
git apply --check "$RECIPE/writer.patch"
git apply "$RECIPE/writer.patch"
export CARGO_TARGET_DIR="$OWNED_WRITER/expanded-target"
cargo build --locked --offline --release --manifest-path docs/labs/question-causal-state/direct-retry/Cargo.toml
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
"$RECIPE/calibrate-wick.sh" "$OWNED_WRITER" "$SEALED_4169" \
  "$RECIPE/verify-calibration.jq" "$CARGO_TARGET_DIR/release/direct-retry-writer"
```

Calibration replays four historical populations and compares all supplied-state and evidence-mode outputs byte for byte to #4169. The neutral arms check the first-pass physical prefix and the raw proposal/emission at every reached pivot. Primary native also checks the exact original neutral lookup against #4169. Historical and finite checks do not establish fresh-panel generalization or trained capability.
