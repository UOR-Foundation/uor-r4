# REPORT for Option A Studio Usability, Speed, UOR Self-Awareness, and Rust Build Port (`antigravity-32`)

Lab: `antigravity`. Item: [studio-lexlean-mvm-workbench](../../../../roadmap/items/studio-lexlean-mvm-workbench.md) (#3939). Base: `ecda1987e` (`ORDER.md` committed alone first at `bbba2bfed`). GPU spend: `$0.00`.

## What did not work

- **Added `<prism-search-replace>` boilerplate in `FOUNDRY_BUILD_SYSTEM_PROMPT` & `sparse 1536` test (`task-13415`, `task-13448`, `task-13453`, `task-13467`):** Adding multi-line `<prism-search-replace>` placeholder comments (`// exact existing lines` / `// replacement lines`) into `FOUNDRY_BUILD_SYSTEM_PROMPT` caused `Qwen3-0.6B` to drop the no-markdown-fence rule on Todo Turn 1 (putting ```` ```tsx ```` inside `<prism-write>` with the closing ```` ``` ```` outside `</prism-write>`, triggering `src/App.tsx:48:0 ERROR: Unterminated string literal`), and to echo the placeholder comments verbatim on Turn 2. Restoring the proven 4-rule `<prism-write>` wording in `FOUNDRY_BUILD_SYSTEM_PROMPT`, removing `studio_set_holo_mlp_mode('sparse', 1536)` to stay 100% 0-LSB exact, and adding `stripOuterFences` inside `parsePrismTags` (handling unpaired opening or closing fences in `<prism-write>` and `<search>/<replace>`, keeping `<prism-search-replace>` active for `FOUNDRY_SYSTEM_PROMPT` / auto-repair / custom endpoints) fixed both Turn 1 and Turn 2 completely.
- **250ms V13 abort race locking out post-cancel `#/chat` turns (`task-13525`, `task-13560`, `task-13574`):** Pressing Stop/Cancel during `#/chat` generation and immediately sending another prompt failed with `error: "A V13 generation turn is already active"`, `queuePaused: true`, `pauseReason: "stop"`, `queueLen: 1`. In `uor-r4-runtime.mjs`, `callV13Worker`'s `onAbort` rejected after 250ms before the Web Worker reached `wasm.v13_cancel_turn(turnId)`, releasing `serializeOp` early while the previous WASM turn was still mid-step; additionally, `chat-queue-controller.mjs` checked `!j.state.active` before auto-resuming a `pauseReason === 'stop'` queue on `SUBMIT`. Increasing the worker-cancel failsafe in `uor-r4-runtime.mjs` to `15000ms`, tracking `activeTurnPromise` in `uor-v13-worker.mjs` so a new turn awaits cancellation of any prior active turn and `finally` always frees unfinished WASM turns, and auto-resuming whenever `j.state.paused && j.pauseReason === 'stop'` eliminated the lockup.
- **Initial `studio_phase4a.test.mjs` and `studio_phase1_3.test.mjs` breakages (`task-13368`, `task-13515`):** Moving `stripOuterFences` and `parseSearchReplaceHunks` inside `parsePrismTags` preserved `studio_phase1_3.test.mjs`'s isolated `loadParsePrismTagsFromHost()` extractor, and updating `studio_phase4a.test.mjs` regex expectations (`mapLimit` concurrency `6`, `defaultSpeculative = true`, `FOUNDRY_BUILD_SYSTEM_PROMPT` import, `repoRoot`) resolved all test mismatches (`35/35` pass). Note that legacy upstream `chat_queue_model.test.mjs` fails with `ENOENT` on missing vendored `verification/chat-queue-vectors.json` (pre-existing outside `uor-r4`'s 7 Studio suites).

## What changed

- **`#/chat` Usability, Queue & Preview Focus Fixes ([`chat-queue-controller.mjs`](../../../../../web/studio/foundry/studio/shell/chat-queue-controller.mjs), [`host.js`](../../../../../web/studio/foundry/studio/shell/host.js), [`preview-permissions.mjs`](../../../../../web/studio/foundry/studio/shell/preview-permissions.mjs), [`HomeChatSurface.tsx`](../../../../../web/studio/foundry/studio/vendor/prism/hologram.screens/HomeChatSurface.tsx), [`PlainChat.tsx`](../../../../../web/studio/foundry/studio/vendor/prism/hologram.screens/PlainChat.tsx), [`hologram.screens.mjs`](../../../../../web/studio/foundry/studio/vendor/prism/hologram.screens.mjs)):**
  - Fixed `chat:cancel` in `host.js` / `chat-queue-controller.mjs` to return `boolean` matching `src/ipc/types/chat.ts:500`; auto-resumed `pauseReason === 'stop'` queues on `SUBMIT` (preserving `'manual'` pauses).
  - Guarded `deny.focus()` in `preview-permissions.mjs` against stealing focus from active editable inputs (`isContentEditable`, `INPUT`, `TEXTAREA`).
  - Added `StudioModelStatusBar` inside `ChatComposer` in `PlainChat.tsx` (subscribing to `uor-r4:progress` + `uor-r4:status` for hydration/prefill state), fixed `packsTotal ?? 9` in `HomeChatSurface.tsx`, added TS-safe `uor-r4:prewarm` (`{ mode: "build" }`) on `home.tsx` and `chat.tsx`, early-mount `fallbackDraft` preservation in `ChatInput.tsx`, and `try/catch` around `streamMessage(...)` so `isAwaitingTurnAcceptanceRef` never wedges `true`.
- **Browser Speed, Worker Serialization & Compile Recovery ([`uor-v13-worker.mjs`](../../../../../web/studio/foundry/studio/shell/uor-v13-worker.mjs), [`uor-r4-runtime.mjs`](../../../../../web/studio/foundry/studio/shell/uor-r4-runtime.mjs), [`host.js`](../../../../../web/studio/foundry/studio/shell/host.js), [`r4-agent-loop.mjs`](../../../../../web/studio/foundry/studio/shell/r4-agent-loop.mjs)):**
  - Upgraded OPFS cache reads/writes in `uor-v13-worker.mjs` to use `fh.createSyncAccessHandle()` with `getFile()`/`createWritable()` and IDB fallbacks, added `pack_seal.json` fast-path skipping redundant per-pack/per-piece SHA-256 hashing when cached pack byte length and seal match, raised pack concurrency to `6`, guarded `if (!anyMemoryPack)` before setting OPFS/IDB backend status, enabled exact 0-LSB `defaultSpeculative = true`, and serialized WASM turn cleanup with `activeTurnPromise` + `finally` `v13_cancel_turn` + `15000ms` abort settle in `uor-r4-runtime.mjs`.
  - Added `<prism-search-replace>` XML (`<search>/<replace>`) and git (`<<<<<<< SEARCH`) parsing + path-traversal blocking in `parsePrismTags`, resolution in `applyPrismTags`, patch compaction in `compactBuildHistory`, `max_seq`-aware `computedMaxNew` (`[512, 1536]` Build / `[384, 768]` Chat), shared `checkProjectProblems(appId)`, and 1-step automatic compile-error self-repair in `chatTurn`.
- **UOR Self-Awareness ([`scripts/studio/build-standards-index.mjs`](../../../../../scripts/studio/build-standards-index.mjs), [`host.js`](../../../../../web/studio/foundry/studio/shell/host.js), [`r4-agent-loop.mjs`](../../../../../web/studio/foundry/studio/shell/r4-agent-loop.mjs)):**
  - Added `uor-r4-self-identity` section (`32` total sections), pure-integer non-transformer WASM identity grounding in `FOUNDRY_CHAT_SYSTEM_PROMPT` / `FOUNDRY_SYSTEM_PROMPT`, and architecture triggers in `FOUNDRY_DOMAIN_RE` while keeping casual greetings (`"hi how are you"`) ungrounded.
- **Rust Port of Studio Build Pipeline ([`Cargo.toml`](../../../../../web/studio/foundry/studio/core/Cargo.toml), [`stamp_shell.rs`](../../../../../web/studio/foundry/studio/core/src/bin/stamp_shell.rs), [`build_foundry_studio.sh`](../../../../../web/studio/build_foundry_studio.sh)):**
  - Added `--locked` Rust binary `stamp-shell` implementing `stamp`, `provenance`, and `stage-dist` in `core/Cargo.toml` without adding dependencies or touching `Cargo.lock`, replacing all `python3` invocations in `web/studio/build_foundry_studio.sh`.
- **Tests ([`studio_phase4a.test.mjs`](../../../../../web/studio/foundry/studio/tools/studio_phase4a.test.mjs), [`verify_foundry_studio.mjs`](../../../../../web/studio/verify_foundry_studio.mjs)):**
  - Added unit coverage for `createSyncAccessHandle`, `pack_seal.json`, `defaultSpeculative = true`, `chat:cancel`, `uor-r4:prewarm`, `<prism-search-replace>` XML/git hunks, unpaired markdown fences, and UOR self-identity gating, plus Check `5a2` headless Chrome CDP coverage for UOR self-identity, `#/chat` real typing, `StudioModelStatusBar`, Stop button cancel, idle boolean `chat:cancel`, and immediate post-cancel re-send.

## Measurements

- Built `web/studio/dist/`: `485` files (`482` closure files in `manifest.json`, closure `acc62cb7b218dcb53cda58c04038834d753ef9c05695552353828c585ab6c959`).
- `web/studio/build_foundry_studio.sh`: `0` `python` invocations.
- `standards-index.json`: `51,078` bytes (`< 110 KB`), `32` sections (`sha256: adb706b17387c082d52f2a7b6309e58932b2baf14eb3357f75b545b1772de86f`).
- `host.bundle.js`: `102` inputs, `1,045,783` bytes (`sha256: fb71bc730ac4b32376079305e46b61ebd68ad381033f622f548834942fe7c2db`).
- Serving WASM (`web/studio/pkg/uor_r4_integer_bg.wasm`): `sha256: 7ee2e36858e3a9bd327f2051c9c833792b7857e9b7f9fb8407f49e7246bad389`, `7/7` D80/D81 entrypoints PASS (`float=0`).
- Ratchet baselines (`uor-harness ratchet`): `d23` `4451` across `165` files, `d25` `93` across `26` files (`0` tensor-core intrinsics), `d32` `31` across `1` files (`0` regressions).

## Checks run at the head

All checks below passed on the final code tree (`HEAD`):
- `bash web/studio/build_foundry_studio.sh` (`task-13596`): PASS (`485` files, closure `acc62cb7b218dcb53cda58c04038834d753ef9c05695552353828c585ab6c959`, zero `python` calls).
- `(cd web/studio/foundry/studio/vendor/prism && node hologram.typecheck.mjs)` (`task-13596`): PASS (`adds no type error to upstream's own (28)`, `48198 ms`).
- `node web/studio/foundry/studio/tools/host_bundle.mjs --check` (`task-13596`): PASS (`102 inputs, 1045783 bytes`).
- `node web/studio/foundry/studio/tools/shell_parse.mjs` (`task-13596`): PASS.
- `node --test` across all 7 UOR-R4 Foundry suites (`prism_r4_route`, `command_ownership_registry`, `custom_api_endpoint`, `generation_patch`, `studio_phase1_3`, `studio_phase4a`, `stage3_os_github_stitch`) (`task-13596`): **`35/35` PASS, `0` failed** (`389.403959 ms`).
- `node web/studio/verify_studio_worker.mjs` (`task-13596`): PASS (`ALL STUDIO WORKER CHECKS PASSED`, `remoteRequests: 0`).
- `bash scripts/studio/runtime-files.sh --verify web/studio/dist --typed` (`task-13596`): PASS (`Foundry runtime + 0 model artifacts + 482 closure files verified`).
- `python3 scripts/audit_zero_matmul_wasm.py web/studio/pkg/uor_r4_integer_bg.wasm --serving --call-graph --tap` (`task-13596`): PASS (`ok 1..7`, `float=0`).
- `CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" node web/studio/verify_foundry_studio.mjs web/studio/dist` (`task-13596`, Chromium CDP on `/` & `/uor-r4/studio/`): PASS (`ALL FOUNDRY STUDIO CDP CHECKS PASSED`; V13 prewarm `294` tok & `0`-LSB parity OK; Home Chat + Todo Turn 1 & Turn 2 + `#/chat` real UI typing/Stop/cancel/post-cancel re-send & UOR identity OK; `Qwen3-1.7B`, Linux `6.18.7`, GitHub, Stitch, `.holo`, and Custom AI API Endpoint OK).
- `uor-harness ratchet d23`, `d25`, `d32`: PASS (`4451`, `93`, `31` unchanged).

## Skills used

- Standard git, Cargo (`--locked`), `wasm-pack`, Node test runner, headless Chromium CDP, and `uor-harness` loop workflow.

## Still open

- Staged harness checks (`check --staged`, `loop report --check`, `loop pr-check`), PR against `main`, fresh-context `pro` exact-head adversarial review, `[antigravity] uor-review v1`, merge into `main`, `--typed` deploy to `gh-pages`, live Chrome CDP check on `https://uor-foundation.github.io/uor-r4/studio/`, and worktree/branch cleanup (`$0.00` GPU spend).

## Plain summary

Fixed the `#/chat` usability and post-cancel queue lockup bugs (boolean `chat:cancel`, auto-resuming stopped queues on `SUBMIT`, synchronizing worker cancellation via `activeTurnPromise` and a `15000ms` runtime abort settle so rapid post-cancel sends never hit `"A V13 generation turn is already active"`, editable-focus guard on preview permissions, `StudioModelStatusBar` above `<ChatInput>`, and draft/error guards), sped up local browser loading and generation with OPFS `createSyncAccessHandle()`, `pack_seal.json` re-hash skip, `mapLimit` concurrency `6`, 0-LSB `speculative: true`, `build` prewarm, `<prism-search-replace>` surgical patch support, dynamic `maxNewTokens`, and 1-step compile self-repair, added UOR pure-integer self-awareness grounding, and ported `web/studio/build_foundry_studio.sh` from Python to a `--locked` Rust `stamp-shell` binary — passing build, typecheck, `35/35` unit tests, WASM zero-matmul audits, ratchets, and full dual-origin Chrome CDP E2E (`$0.00` GPU spend).
