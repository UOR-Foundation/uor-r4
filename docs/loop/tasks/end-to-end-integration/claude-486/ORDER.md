# ORDER: end-to-end-integration, claude-486 (fix `main`'s build for `uor-r4-integer`, `uor-chat` and `butterfly-v4`; build-only)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-484](../claude-484/REPORT.md).

## Owner approval

Casey (owner) sent this in the [claude] top session's chat at `2026-12-04T14:37:32Z` (transcript timestamp), as the first of two pasted directives, with "first … then" around them. The second directive is claude-485 (Stage 1 of Path A), which waits for this one. The first, quoted verbatim:

> OWNER DIRECTIVE — Fix `main` build for `uor-r4-integer`, `uor-chat`, and `butterfly-v4` (build-only PR)
> `main` currently fails to build `crates/uor-r4-integer` (PR #4139 removed `validate_prefix` from `discrete_d11.rs` while `crates/uor-r4-integer/src/discrete_d11.rs:5020` and eight `discrete_d11/native_*.rs` submodules still call it), forcing every `butterfly-v4` unit to copy an old commit (`6f670c82`) just to compile.
> Please open one narrow, build-only PR on `main` (no model, training, or benchmark changes):
> 1. Restore/fix `validate_prefix` (and any other compile errors in `uor-r4-integer`, `uor-r4-tokenizer`, `uor-chat`, `butterfly-v4`, and `serving-wasm` on `main`).
> 2. Verify `cargo check` and `cargo test` pass cleanly for `uor-r4-integer`, `uor-chat`, and `butterfly-v4` directly from `main` with zero borrowed-commit workarounds.
> 3. Confirm `uor-chat` built from `main` still handles consecutive `User:` turns and reproduces `claude-468`'s `m2-fresh256` replies byte-for-byte.
> 4. Merge cleanly so the next trunk-architecture unit builds straight off `main`.

[claude]'s reading:
- "Build-only" means no change to any model, training path, artifact format or benchmark. The fix restores code `main` already had and keeps #4139's additions.
- "Byte-for-byte" is judged on the triples `[k, reply, stop]` that claude-468's `run.sh` projected from the client's `replies.json`. The reference is claude-468's committed `kv-ptr-adv-fresh-client-replies.json`.
- "Consecutive `User:` turns" is the `m2-fresh256` conversation shape itself: each of the 256 is three consecutive user turns, the told facts and then the question.

## What [claude] checked before this ORDER

- **Cause:** PR #4139's sync merge `cae83bd9b` (parents `cae83bd9b^1` on `codex/orderfree-client-state-21`, `cae83bd9b^2` = main `20f05af7b`, base `8e5f5bf68`) kept the branch side of `uor-chat.rs` and `discrete_d11.rs`. It dropped about 1,000 lines of main's changes to them, `validate_prefix` among them. Both files on `main` are byte-identical to that merge commit's.
- **Why CI did not catch it:** the default `uor-r4-integer` build compiles only the facade. The serving features (`serving-wasm`, `reader-serving`, `p1-count-serving`, `butterfly-v4-serving`) expose the errors.
- Unit number: claude-486 had no folder, branch, PR or Wick folder.

## Work

1. Redo `cae83bd9b`'s merge for the two files as a three-way merge of its own parents; resolve each conflict keeping both sides' intent; fix what remains to compile.
2. `cargo check` for every feature of `uor-r4-integer`, plus `uor-r4-tokenizer` and `butterfly-v4`; `cargo test` for the same.
3. Build `uor-chat` from this branch on Wick (CPU, `chat-client,butterfly-v4-client`) and replay claude-468's `s5000` on `m2-fresh256` with claude-466's `fresh-client.sh`; compare with claude-468's committed replies.
4. REPORT; PR; fresh review; queue; verify on fresh `main`.

## Native-space contract (D85)

No training, no model, no artifact format change. Replay oracle: the client's replies equal claude-468's byte for byte on 256/256.

## Scope

- `crates/uor-r4-integer/src/bin/uor-chat.rs`
- `crates/uor-r4-integer/src/discrete_d11.rs`
- `crates/uor-r4-integer/src/discrete_d11/action_reader.rs` (test module only)
- `crates/uor-r4-integer/src/stack/synthetic.rs` (fixture fields only)
- `docs/loop/tasks/end-to-end-integration/claude-486/**`
