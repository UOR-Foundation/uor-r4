# REPORT: end-to-end-integration, claude-486 (fix `main`'s build for `uor-r4-integer`, `uor-chat` and `butterfly-v4`; build-only): **`uor-r4-integer` now checks under every serving feature and every client feature (library and binaries). `cargo test` passes 816 library and 865 integration tests; the 6 failures need bundle files absent from this laptop. `uor-r4-tokenizer` passes 27 and `butterfly-v4` 40. `uor-chat` built from this branch replays claude-468's `s5000` on `m2-fresh256` byte for byte (256/256, `a2419328…`). No model, training or benchmark change.**

Lab: claude. Date: 2026-12-04 (UTC). Order: [ORDER.md](ORDER.md). Evidence: [evidence/replay.json](evidence/replay.json).

## What did not work, first

- **[claude] Six integration tests fail, from missing files, not from this change.** All six are in `tests/adversarial_challenger_m1_token_boundary.rs`. It reads two bundles at fixed paths under `/Users/casey.allard/uor-r4-investigations/integer-serving-20260925/`, which do not exist on this laptop since the 20 October workspace reset. The test file was last changed in #2320, and this PR does not touch it.
- **[claude] `--all-targets` still fails for the client-only features** (`chat-client`, `butterfly-v4-client`, `butterfly-v3-client`, `p4-only-client`) and for the default build. The failing targets are integration tests that import serving-only items such as `Bundle` and `ChatSession`. Under `chat-client` alone, `uor-chat`'s own deliberate `compile_error!` ("uor-chat requires a serving client feature") also fires. These features' library and binaries build (table below), and this PR touches no test file. [claude] did not check these failures against the old `main`, because that build stops earlier, in the library.
- **[claude] `home-release-dev` is used and not declared.** #4139's `question_reader.rs` and `uor-chat.rs` use `#[cfg(feature = "home-release-dev")]`, but `Cargo.toml` has no such feature, so the compiler warns, and the gated controls cannot be built. This PR leaves that alone; adding the feature is not a build fix.
- **[claude] The replay ran on Wick only.** The client was built from this branch on Wick's CPU. No laptop (M1) copy of `uor-chat` was built from this branch; claude-468 had already shown laptop and Wick replies equal for the same client.

## What changed

**Cause.** PR #4139's sync merge `cae83bd9b` (parents: the branch `codex/orderfree-client-state-21` and main `20f05af7b`; base `8e5f5bf68`) kept the branch side of `uor-chat.rs` and `discrete_d11.rs`. On main's side, it kept +2,370/−477 of the +3,358/−524 lines. Among what it dropped: `validate_prefix`, the occurrence/opening trunk read, the `native_*` schema branches, the interval, termination and whole-turn serving path in `uor-chat`, the `p4` source-gate and lexical flags, and two writer tests. Both files on `main` were byte-identical to the merge commit's. Default CI did not see it, because the default build compiles only the facade.

**Fix.** The two files are replaced by a proper three-way merge of that commit's own parents (`git merge-file p1 base p2`). That gave 11 conflicts in `uor-chat.rs` and 9 in `discrete_d11.rs`. Each was resolved keeping both sides' intent:

- `uor-chat.rs`:
  - #4139's question-reader flags and main's interval and termination flags are both kept.
  - `--say`, `--script` and `--messages` are all accepted.
  - `text_mode` keeps #4139's `(BoundDiscreteTokenizer, protocol)` pair; main's three sites read `tokenizer.codec()`.
  - main's EOS stop (`discrete_eos_ends_generation`) replaces the branch's older check. main pushed the EOS id into `generated_ids` before stopping, and #4139's side (like the merge base) stopped without pushing it; this keeps main's order, which `main` already had before #4139. #4139's reader replies and `--script` path do not pass through this loop.
  - `--ordinary-termination-capture` and `--interval-features` now also refuse `--script`, as they already refused `--say` (a review finding: `--script` returns early, so the capture would have been silently skipped).
  - The `--say` prompt is encoded as #4139 does: user prefix with range, then BOS. That yields the same tokens as main's `encode_assistant_prefix`.
- `discrete_d11.rs`:
  - `causal_geometric_read` takes the occurrence source again and calls `causal_geometric_read_with_occurrence`. That runs #4139's `causal_geometric_pre_gate`, then the pointer gate, with the occurrence or opening choice.
  - `validate_prefix` is back.
  - `artifact_schema` checks `role_action` first, then main's `native_*` schemas.
  - #4139's test helpers (`plain_route_shape`, `role_action_parent`) and main's two writer tests are both kept.
- Two compile fixes on top of the merge, in `discrete_d11.rs`:
  - `read_container(&full, ContainerSlot::Artifact)`, for #4139's slot enum;
  - `role_action: None` in the parsed-artifact initializer.
- Test-only drift:
  - a `BTreeMap` import in `action_reader`'s tests;
  - `terms: 1, counts: Vec::new()` and `hamming_ask: None` in `stack::synthetic`'s fixture. Empty `counts` means one term per block, as every historical route has.

Diff against `main`: 4 files, +973/−55.

## Measurements

| Check (laptop, `~/.cargo/bin/cargo`) | Result |
|---|---|
| `check -p uor-r4-integer --all-targets`, `serving-wasm`, `reader-serving`, `p1-count-serving`, `butterfly-v4-serving`, each alone and all together | 0 errors |
| `check -p uor-r4-integer --lib --bins`, `butterfly-v4-client`, `p4-only-client`, `butterfly-v3-client`, `chat-client,butterfly-v4-client` | 0 errors |
| `check -p uor-r4-integer` (default lib) | 0 errors |
| `test -p uor-r4-integer --lib --bins`, all four serving features | 816 + 41 passed, 0 failed, 1 ignored |
| `test -p uor-r4-integer --tests`, all four serving features | 865 passed, **6 failed** (missing bundle files, above), 1 ignored |
| `test -p uor-r4-tokenizer` | 27 passed |
| `test` on `butterfly-v4` (`claude-457/butterfly-v4`, no borrowed commit) | 40 passed |

**Replay ([evidence/replay.json](evidence/replay.json)), on Wick's CPU:**
- **Build:** `uor-chat` built from this branch (`7e8faeec`, `--release`, `chat-client,butterfly-v4-client`), `0141bc51…`. Its 5 tests pass, claude-466's per-turn test among them.
- **Input:** claude-468's `s5000` (`2770e0d0…`, equal to claude-468's pin) with tokenizer `a9fb13f7…`, through claude-466's `fresh-client.sh`, unchanged, on the 256 `m2-fresh256` conversations. Every conversation is three consecutive `user` turns.
- **Result:** 0 client errors; 256 of 256 replies stop on EOS; 37 s wall time.
- **Comparison:** the `[k, reply, stop]` projection hashes to `a2419328…` and is byte-identical (`cmp`) to claude-468's committed `kv-ptr-adv-fresh-client-replies.json`.

## Checks run at the head

- [claude] Every result above was run at `7e8faeec` (code), before main's documents-only claude-484 merge was brought in (`75e72ff9`). The merge changed no code.
- [claude] The merge redo was checked against the lossy merge: `discrete_d11.rs` regains `validate_prefix` and main's 358 lines of writer tests; the `cae83bd9b` versions of both files equal `main`'s (`cmp`).
- [claude] Nothing ran on a GPU. Wick's GPU was untouched (4 MiB used). Cost: $0, no pod.

## Skills used

- [claude] `native-space-cycle`: the client replay is the bit-for-bit oracle; no state, operator or format changed.
- [claude] L-007: the six failing tests were classified as instrument (missing input files) by their panic messages, before reading the suite as green.

## Still open

- [claude] Declaring `home-release-dev` in `Cargo.toml`, and making the client-only `--all-targets` integration tests build. Neither is needed to build `uor-chat`, `butterfly-v4` or the serving library; both are left to a later unit.
- [claude] Next is claude-485 (Stage 1 of Path A), which the owner ordered after this fix. It now bases on `main` with no borrowed commit.

## Plain summary

A merge on 1 December lost about a thousand lines of code, so the chat program and the model library no longer compiled on `main`, and every new experiment had to start from an old copy. This change puts the lost code back alongside the newer code that replaced it, and fixes a few small test files that had fallen behind. Everything now builds and the tests pass, apart from six that need files that are no longer on this laptop. The rebuilt chat program gives exactly the same 256 answers as the claude-468 model did before.
