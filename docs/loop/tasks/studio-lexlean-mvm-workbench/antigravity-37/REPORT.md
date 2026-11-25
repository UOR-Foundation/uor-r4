# REPORT: studio-lexlean-mvm-workbench, antigravity-37

Lab: `antigravity`. Order: [`ORDER.md`](ORDER.md). Item: [`studio-lexlean-mvm-workbench`](../../../../roadmap/items/studio-lexlean-mvm-workbench.md) (Issue `#3939`, M7). Base: `1317048cf` (`ORDER.md` committed alone first at `59066f66e`). GPU spend: `$0.00`.

## What did not work

- Adding `verdant_studio.rs` (`852,859` B) caused `stamp-shell provenance` in `web/studio/build_foundry_studio.sh` step 8/9 to hang indefinitely when archiving crate sources into a `.tar.gz`: [`stamp_shell.rs`](../../../../../web/studio/foundry/studio/core/src/bin/stamp_shell.rs#L677-L684) wrote all `tar_bytes` synchronously to `gzip`'s `stdin` before calling `gz.wait_with_output()`, overflowing the 64 KB OS pipe buffer and deadlocking `gzip`. Fixed cleanly by spawning a scoped writer thread with `std::thread::scope` while `gz.wait_with_output()` drains `stdout`/`stderr` concurrently.
- Deep recursive JSON/LexLean emission in `verdant_studio.rs` required bumping the `wasm32-unknown-unknown` target stack size in [`build_foundry_studio.sh`](../../../../../web/studio/build_foundry_studio.sh) (`RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-zstack-size=8388608"`).
- Existing integration tests `web/studio/foundry/studio/core/tests/{corpus,publish}.rs` reference uncommitted `../model/*.json` fixtures not present in clean git worktrees (`model/corpus.json`, `model/publish.json`, `model/objects/publish/hello.holo`), so Cargo tests were verified with `--lib --test verdant_studio` rather than bare `--tests`.

## What changed

- **Lean-certified `afflom/verdant-studio` backend vendored into `core.wasm`:**
  - [`web/studio/foundry/studio/core/src/verdant_studio.rs`](../../../../../web/studio/foundry/studio/core/src/verdant_studio.rs) (`852,859` B, SHA-256 `1642b5877447becf3d28ab4f5af119e7100f9690b85dffc6895fda80a76ce55f`) and [`verdant_provenance.json`](../../../../../web/studio/foundry/studio/core/src/verdant_provenance.json) (`792` B, SHA-256 `c13d8b78c7d3a6d9aa617b1bc93e665fe93f86221cdd81e77e87f9e92157aea0`): Imported verbatim from `afflom/verdant-studio` (`MIT OR Apache-2.0`, `#![forbid(unsafe_code)]`, `core`/`std` only, zero floats, zero external dependencies, zero edits to `Cargo.toml`/`Cargo.lock`).
  - [`web/studio/foundry/studio/core/src/verdant_driver.rs`](../../../../../web/studio/foundry/studio/core/src/verdant_driver.rs) (`20,334` B, SHA-256 `960654e7958b0deff9239c7924163bbf9b62e61b2dd568118692c144726c08a6`), [`lib.rs`](../../../../../web/studio/foundry/studio/core/src/lib.rs), [`abi.rs`](../../../../../web/studio/foundry/studio/core/src/abi.rs): Implemented `#![forbid(unsafe_code)]` isolated virtual-FS driver (`run_from_json`) over `BTreeMap` + `BTreeSet` normalizing `/workspace` and relative paths, refusing `..`/NUL/outside-root traversal and OS process spawn (`Request::C10..C12`), seeding minimal registers (`app/lexlean.toml`, `model/{bindings,encodings,mappings,matrix,queue}`, `app/src/Catalog`), supporting `inline_input`, and routing `abi.rs` `op: "verdant-studio"` in `core.wasm`.
  - [`web/studio/foundry/studio/core/src/bin/stamp_shell.rs`](../../../../../web/studio/foundry/studio/core/src/bin/stamp_shell.rs) & [`web/studio/build_foundry_studio.sh`](../../../../../web/studio/build_foundry_studio.sh): Fixed `cmd_provenance` `gzip` pipe deadlock with `std::thread::scope` and configured 8 MiB WASM stack size (`-zstack-size=8388608`).
- **Studio `verdant_plan` tool wiring & curated standards index:**
  - [`web/studio/foundry/studio/shell/r4-agent-loop.mjs`](../../../../../web/studio/foundry/studio/shell/r4-agent-loop.mjs) & [`host.js`](../../../../../web/studio/foundry/studio/shell/host.js): Added `verdant_plan(op, input?, args?)` to `FOUNDRY_CHAT_TOOL_SYSTEM_PROMPT`, `FOUNDRY_SYSTEM_PROMPT`, `TOOL_INTENT_RE`, `FOUNDRY_TOOL_NAMES`, and `BARE_TOOL_PROMPT_RE`; wired `VERDANT_PLAN_OPS`, `runVerdantPlanInCore()`, and `window.__uorR4.verdantPlan`; kept `FOUNDRY_CHAT_SYSTEM_PROMPT` completely tool-free and left IPC `command-registry` (`368/179/310/306`) unchanged.
  - [`scripts/studio/build-standards-index.mjs`](../../../../../scripts/studio/build-standards-index.mjs): Updated `foundry-tools-and-holo` (`web_search`, `verdant_plan`) and added 3 curated sections (`verdant-studio-certified-api`, `verdant-studio-admission-and-strata`, `verdant-studio-game-and-web-standards-catalog`).
- **Tests:**
  - [`web/studio/foundry/studio/core/tests/verdant_studio.rs`](../../../../../web/studio/foundry/studio/core/tests/verdant_studio.rs): Added 3 Cargo tests covering provenance SHA-256 verification, virtual-FS `check`/`next`/`agenda`/`admit`/`record-decision`/`propose-encoding` workflows, and path traversal / outside-workspace refusal.
  - [`web/studio/foundry/studio/tools/studio_phase4a.test.mjs`](../../../../../web/studio/foundry/studio/tools/studio_phase4a.test.mjs): Added 3 Stage A2 tests covering `buildStandardsIndex` sections & `< 110 KB` budget, `verdant_plan` routing + tool-free Home Chat preservation, and live `WebAssembly.instantiate` execution of `core.wasm` `holo_run` for `verdant-studio` operations and traversal refusal.

## Measurements

- **`core.wasm`:** `946,634` B (SHA-256 `201c0cf45373347591f1d1ff44815b47c15a3e65796037164c81b867dea50ca5`, well below `2.5 MB`).
- **`standards-index.json`:** `55,271` B (`35` sections, SHA-256 `1a6e74a284d46aed9f589f861be6dbaf554ffaf69bfaf90032b00bf82f1937a0`).
- **`host.bundle.js`:** `1,056,991` B (`103` inputs, SHA-256 `1de6fd8227599dc3d466d040ca4e6b5d841c84f6e857437005eed444264da7d3`).
- **`stamp-shell provenance` & bundle:** `483` closure files (`486` total files staged into `web/studio/dist/`), closure `f4db55fc3042c11ee16c1e53126ac9775ec3f2aabcba791b995b1be0bb6a7581`.
- **WASM zero-matmul & zero-float audit (`uor_r4_integer_bg.wasm`, `1,289,272` B, SHA-256 `1f018be5955c034d04ecbcccc28388bca7f310b6add9a84293b448f40f3236ac`):** `ok 1..7`, **`float=0`, `unclassified=0`** on all 7 entrypoints (`loadStack`, `step`, `saveSession`, `restoreSession`, `weightsPerToken`, `stack::IntegerStackSession::step`, `stack::stack_argmax`).
- **Foundry Studio CDP E2E (`verify_foundry_studio.mjs web/studio/dist`):**
  - Root `/`: Home Chat Turn 1 (`34` chars) & Turn 2 (`126` chars), Build App tool round-trip (`app=2`), Linux `6.18.7` VM, GitHub/Stitch, Custom AI API Endpoint, `Qwen3-1.7B` mount `50,674 ms` (`opfs`), `TTFT=2,159 ms`, `7.69 tok/s`, `total=3,171 ms`.
  - Subpath `/uor-r4/studio/`: Home Chat Turn 1 (`34` chars) & Turn 2 (`126` chars), Build App tool round-trip (`app=2`), Linux `6.18.7` VM, GitHub/Stitch, Custom AI API Endpoint, `Qwen3-1.7B` mount `40,012 ms` (`opfs`), `TTFT=2,129 ms`, `7 tok/s`, `total=3,261 ms`.
- **GPU spend:** `$0.00` (`Running: 0 pod(s), $0/h of $8.00/h`).

## Checks run at the head

- `cargo test --locked --manifest-path web/studio/foundry/studio/core/Cargo.toml --lib --test verdant_studio`: **`3 passed; 0 failed`**.
- `bash web/studio/build_foundry_studio.sh`: **PASS** (`486` staged files, `core.wasm` `946,634` B).
- `(cd web/studio/foundry/studio/vendor/prism && node hologram.typecheck.mjs)`: **PASS** (`adds no type error to upstream's own (28)`).
- `node web/studio/foundry/studio/tools/host_bundle.mjs --check` & `shell_parse.mjs`: **PASS**.
- `node --test web/studio/relay/relay.test.mjs web/studio/foundry/studio/tools/{prism_r4_route,command_ownership_registry,canonical_generation_ownership,preview_permissions,custom_api_endpoint,generation_patch,studio_phase1_3,studio_phase4a,stage3_os_github_stitch}.test.mjs`: **`65/65` PASS, `0` failed, `0` skipped** (2 suites).
- `CHROME_BIN="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" node web/studio/foundry/studio/tools/command_ownership_registry_browser.mjs`: **PASS** (`commands: 368`, `handlers: 179`, `inputs: 310`, `outputs: 306`, `pageExceptions: 0`).
- `node web/studio/verify_studio_worker.mjs`: **PASS** (`ALL STUDIO WORKER CHECKS PASSED`, `remoteRequests: 0`, `saveRestoreBitIdentical: true`).
- `bash scripts/studio/runtime-files.sh --verify web/studio/dist --typed`: **PASS** (`483` closure files verified).
- `python3 scripts/audit_zero_matmul_wasm.py web/studio/pkg/uor_r4_integer_bg.wasm --serving --call-graph --tap`: **PASS** (`ok 1..7`, `float=0`).
- `CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" node web/studio/verify_foundry_studio.mjs web/studio/dist`: **PASS** (`ALL FOUNDRY STUDIO CDP CHECKS PASSED`).

## Skills used

- None outside standard harness and Studio verification scripts.

## Still open

- Post-fix `uor-harness` checks (`check --staged`, `ratchet`, `claim-wording`, `loop report --check`, `loop pr-check`), fresh-context `pro` exact-head adversarial review (`APPROVE`), `[antigravity] uor-review v1`, CI + merge queue, and live `--typed` `gh-pages` publication (`$0.00` GPU spend).

## Plain summary

`antigravity-37` completes Stage A2 (`afflom/verdant-studio` integration): vendors the Lean-certified `verdant_studio.rs` planning backend (`852,859` B, `#![forbid(unsafe_code)]`, zero floats/external dependencies) into `core.wasm` behind an isolated virtual-FS driver (`op: "verdant-studio"`), resolves a pre-existing 64 KB `gzip` pipe deadlock in `stamp_shell.rs`, exposes the `verdant_plan` tool in Studio chat/build modes without altering tool-free Home Chat or the IPC command registry, and adds 3 curated Verdant Studio sections to `standards-index.json` (`55,271` B, `35` sections). All Rust `verdant_studio`, Node (`65/65`), worker, WASM `float=0` audit, command-registry browser, and dual-origin Chrome CDP checks pass at `$0.00` GPU spend.
