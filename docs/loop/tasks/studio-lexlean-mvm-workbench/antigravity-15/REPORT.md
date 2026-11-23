# REPORT for Foundry Studio Phase 4A: V13 Speculative Decode, Prewarm, MessageChannel Yield, Auto-RAG Grounding & Cold-SW Hardening (`antigravity-15`)

Lab: `antigravity`. Item: [studio-lexlean-mvm-workbench](../../../../roadmap/items/studio-lexlean-mvm-workbench.md) (#3939). Base: `ca165e41e` (PR #4207, `ORDER.md` committed at `128fe92b3`).

## What did not work

- **Speculative decode speedup vs single-threaded CPU WASM (`defaultSpeculative = false`):** While `HoloTok13SpeculativeDrafter` + `step_speculative_tile` achieved exact `0-LSB` byte-for-byte parity in `uor-foundry-v13-wasm` v2, apples-to-apples benchmarking in Node (`prefill_slice_tokens: 32`, `slice_tokens: 4`, KV flushed to the 285-token prewarmed system prefix before each turn) showed `speculative: true` ran slower on single-threaded CPU WASM than exact decode (`5034 ms` vs `3724 ms` / `8.34` vs `11.28 tok/s` on a 42-token chat prompt with `15` proposed / `0` accepted; `3012 ms` vs `1957 ms` / `6.31` vs `9.71 tok/s` on a 19-token tool prompt with `25` proposed / `2` accepted; `10909 ms` vs `9296 ms` / `11.28` vs `13.23 tok/s` on a 123-token app-edit prompt with `39` proposed / `4` accepted) because verifying unaccepted draft tokens across 28 dense integer layers in scalar/SIMD128 WASM adds per-layer work without GPU tensor parallelism. Kept `speculative` defaulted to `false` on CPU WASM while exposing opt-in `speculative: true` and `configure({ speculative })` with `0-LSB` parity verified for Phase 5 WebGPU.
- **Offline manifest caching gap noticed during plan review:** Prior `uor-v13-worker.mjs` cached `pack_00`..`pack_09` in OPFS/IDB but always fetched `manifest.json` and `manifest.stitch.json` over HTTP, which would trigger remote fetches when `prewarmIfCached` mounts on `Page.reload` if `isV13Cached` only checked `pack_09.pack`. Added OPFS/IDB caching for `manifest.json` and `manifest.stitch.json` with SHA-256 verification and added `hasOfflineV13Cache` checking all three before `prewarmIfCached` mounts.
- **Initial worktree test path & missing local `vendor/prism/node_modules`:** Initial run of `studio_phase4a.test.mjs` missed one `../` in its relative import to `scripts/studio/build-standards-index.mjs` (fixed), and `hologram.typecheck.mjs` required `build_foundry_studio.sh` to run first to populate gitignored `web/studio/foundry/studio/vendor/prism/node_modules`. Initial `task-7944` ratchet step used an outdated `--manifest-path .../tools/uor-harness/Cargo.toml` and was re-run cleanly using the built `/Users/casey.allard/uor-r4/local/harness-target/debug/uor-harness` binary.
- **Vendored upstream workflow tests & Python skip:** Upstream workflow tests under `web/studio/foundry/studio/tools/` remain unrunnable here due to missing vendored `.github/workflows/studio.yml`; all 11 UOR-R4 Foundry unit suites passed (`63/63`). `python3 -m unittest discover -s scripts/tests` passed `35` tests with `1` pre-existing skipped test.

## What changed

- **External `uor-foundry-v13-wasm` v2 (`Casey-allard/lexlean-r4@wasm-v13-foundry`, commit `cf4a769fb9570447c4f8ccf78e08272ad3f2d0ab`):**
  - Exposed `0-LSB` speculative decoding (`HoloTok13SpeculativeDrafter::propose_adaptive_draft_tokens` + `HoloV13Model::step_speculative_tile` with exact stop/max_seq KV rewind), `v13_prewarm_prefix`, and `v13_configure`, compiled with `RUSTFLAGS="-C target-feature=+simd128"`.
  - Pinned updated `uor_foundry_v13_wasm.js` and `uor_foundry_v13_wasm_bg.wasm` hashes/sizes in [`web/studio/foundry-assets.lock.json`](../../../../../web/studio/foundry-assets.lock.json).
- **Worker & Runtime ([`web/studio/foundry/studio/shell/uor-v13-worker.mjs`](../../../../../web/studio/foundry/studio/shell/uor-v13-worker.mjs), [`web/studio/foundry/studio/shell/uor-r4-runtime.mjs`](../../../../../web/studio/foundry/studio/shell/uor-r4-runtime.mjs)):**
  - Replaced `setTimeout(r, 0)` loop yields with a race-free `MessageChannel` `yieldMacrotask` helper, raised `mapLimit(manifest.packs, 4, ...)`, updated turn slicing defaults (`maxNewTokens = 768`, `prefillSliceTokens = 32`, `sliceTokens = 4`), cached `manifest.json` and `manifest.stitch.json` offline in OPFS/IDB, added `prewarm_v13` / `configure_v13` worker actions, exported cache-gated `prewarmIfCached` (`hasOfflineV13Cache`) and `configure` (`defaultSpeculative = false`), and forwarded `prefixReusedTokens`, `draftProposed`, `draftAccepted`, and `mlpMode` telemetry.
- **Studio Self-Knowledge, Auto-RAG Grounding & Cold-SW Hardening ([`scripts/studio/build-standards-index.mjs`](../../../../../scripts/studio/build-standards-index.mjs), [`web/studio/foundry/studio/shell/r4-agent-loop.mjs`](../../../../../web/studio/foundry/studio/shell/r4-agent-loop.mjs), [`web/studio/foundry/studio/shell/host.js`](../../../../../web/studio/foundry/studio/shell/host.js)):**
  - Added `foundry-studio-architecture`, `foundry-tools-and-holo`, and `foundry-browser-apis-and-vm` sections to [`scripts/studio/build-standards-index.mjs`](../../../../../scripts/studio/build-standards-index.mjs).
  - Updated [`web/studio/foundry/studio/shell/r4-agent-loop.mjs`](../../../../../web/studio/foundry/studio/shell/r4-agent-loop.mjs) (`maxNewTokens = 768`, optional `groundingContext` appended after the user prompt on round 0 and preserved across multi-round tool calls so `FOUNDRY_SYSTEM_PROMPT` stays byte-identical for KV prefix reuse, plus telemetry forwarding).
  - Added `buildTurnGroundingContext` (skipping slash/bare tool commands, including Build/Agent file lists and `readSafeAppEnvVars` keys only without secret values, plus bounded `[Standards]` RAG snippets, never written to persisted `messages`), wired `groundingContext` and `768` token limit in `chatTurn` and `home-chat:send`, added idle `uorR4.prewarmIfCached`, exposed helpers on `window.__uorR4`, and added `await workerActive` in `buildPreview` and `compileTailwind`.
- **Tests & E2E ([`web/studio/foundry/studio/tools/studio_phase4a.test.mjs`](../../../../../web/studio/foundry/studio/tools/studio_phase4a.test.mjs), [`web/studio/verify_foundry_studio.mjs`](../../../../../web/studio/verify_foundry_studio.mjs)):**
  - Added unit tests for the new standards sections, prompt/KV-prefix/grounding invariants, and worker/runtime/host contracts, plus CDP checks for `standards:lookup`, keys-only `buildTurnGroundingContext`, `prewarmIfCached` + live `0-LSB` parity pair, and zero-network reload prewarm.

## Measurements

- External V13 WASM v2 (`cf4a769fb9570447c4f8ccf78e08272ad3f2d0ab`):
  - `uor_foundry_v13_wasm.js`: `73,505` bytes, sha256 `e4ea92b79bea247f51366d77b0c630a8defef744f944dee028d3bebb8b9ad63f`.
  - `uor_foundry_v13_wasm_bg.wasm`: `11,431,710` bytes, sha256 `564b69a12fbfe6fad1b5cad1a9fed239cffbc91c5ab29dd2407e6271d035fc03`, `50` `HoloV13Model` functions audited (`compute_float_ops: 0`, `float_ops: 0`, `passed: true`), `11,277` SIMD instructions (`wasm-tools print`).
- Generated `standards-index.json` (on disk after final `unittest`): `49,472` bytes (`< 110 KB`), `sha256: f386cbcab4c2cdfe986819412e3a031e992e9a7f`, `31` sections.
- Built Studio bundle (`web/studio/dist/`): `485` files staged (`482` closure files in `manifest.json`), closure `175f37b1833ea649a7f401f497aede248cde9ae15df88da25a5f1de337c74d64` from `build_foundry_studio.sh` (updated on disk to `6c157248c5a7b935050e3768090537e92c6ed00f16aabf0a56cc6d26c5dd9e1f` after `test_tauri_runtime.py` re-ran `prepare-tauri-runtime.sh`, refreshing `standards-index.json` `generated_at`).
- `host.bundle.js`: `102` inputs, `1,032,329` bytes, sha256 `2310931bf8b5e289ef492ebe897bbbac864c6a0606d88476cb9d05d97508fa58`.
- `stage-studio-site.sh --typed`: `485` file(s), `75,755,520` byte(s), `482` closure files verified.
- Serving WASM (`web/studio/pkg/uor_r4_integer_bg.wasm`): `1,274,400` bytes, sha256 `6c6dd3e5a67794bbd0b4c0dd7f208139a271ad57005af396f866f0e84bd0dd07`, `7/7` D80/D81 entrypoints PASS.
- Ratchet baselines (`uor-harness ratchet`): `d23` `4451` across `165` files, `d25` `93` across `26` files (`0` tensor-core intrinsics), `d32` `31` across `1` files.

## Checks run at the head

- `eval_foundry_v13.py` & `smoke_v13_wasm.mjs` (`task-7741`, external `uor-foundry-v13-wasm` v2) — PASS (`compute_float_ops: 0`, `MOUNT OK`, `STITCH RECOVERY OK`, `PREWARM & CONFIGURE OK`, `0-LSB PARITY OK` on chat & tool turns, `draftAccepted: 2`).
- `node web/studio/foundry/studio/tools/shell_parse.mjs` — PASS (`every shell script parses under the goal the browser uses for it`).
- `node --test` across all 11 UOR-R4 Foundry unit suites (10 existing + `studio_phase4a.test.mjs`) — `63/63` PASS, `0` failed.
- `bash web/studio/build_foundry_studio.sh` — PASS (`Built Foundry Studio in .../web/studio/dist (485 files)`).
- `(cd web/studio/foundry/studio/vendor/prism && node hologram.typecheck.mjs)` — PASS (`adds no type error to upstream's own (28), every ui call is rewritten for Radix (35486 ms)`).
- `node web/studio/foundry/studio/tools/host_bundle.mjs --check` — PASS (`102 inputs, 1032329 bytes`, also re-verified after `unittest`).
- `node web/studio/verify_studio_worker.mjs` — PASS (`ALL STUDIO WORKER CHECKS PASSED`, `remoteRequests: 0`).
- `node web/studio/verify_foundry_studio.mjs web/studio/dist` — PASS on `/` and `/uor-r4/studio/` (`ALL FOUNDRY STUDIO CDP CHECKS PASSED`, `prewarm 304 tok`, `0-LSB parity OK`, `standards:lookup`, keys-only `buildTurnGroundingContext`, zero-network reload, `.holo` publish/inspect/import/export, `liveAfterClearOk`, `holoCacheStillPresent`, zero forbidden IPC errors).
- `bash scripts/stage-studio-site.sh --typed` & `bash scripts/studio/runtime-files.sh --verify` — PASS (`485` files, `482` closure files verified).
- `python3 scripts/audit_zero_matmul_wasm.py web/studio/pkg/uor_r4_integer_bg.wasm --serving --call-graph --tap` — PASS (`ok 1..7`).
- `python3 -m unittest discover -s scripts/tests -p 'test_*.py'` — `Ran 35 tests in 111.026s`, `OK (skipped=1)`.
- `uor-harness ratchet d23`, `d25`, `d32` — PASS (`4451`, `93`, `31` unchanged).

## Skills used

- Standard git, `wasm-pack`, `wasm-tools`, Chromium CDP verification harness, and `uor-harness` loop workflow.

## Still open

- Staged checks (`uor-harness check --staged`, `uor-harness loop pr-check --local`), PR creation, fresh-context `pro` adversarial exact-head review, merge into `main`, worktree/branch cleanup, `--typed` deploy to `gh-pages`, live Chrome CDP check on `https://uor-foundation.github.io/uor-r4/studio/` (cold-visit `holo:publish`, `externalReqs.length === 0`, `standards:lookup`), and planning Phase 4D (`0.6B v2` SFT/GPTQ) + Phase 5 (`Qwen3-1.7B` WebGPU WGSL + 4-worker WASM SIMD `+atomics`).

## Plain summary

Upgraded Foundry Studio's local V13 WASM engine with SIMD128, `v13_prewarm_prefix`, `v13_configure`, and opt-in `0-LSB` speculative decode (kept default `false` on single-threaded CPU WASM where benchmark measurements showed exact decode is faster, while ready for Phase 5 WebGPU); cached `manifest.json` and `manifest.stitch.json` offline so reload prewarm issues zero remote fetches; added `MessageChannel` worker yields, 4-way pack hydration, 768-token turns, non-persisted workspace keys-only + offline Standards auto-RAG grounding (`foundry-studio-architecture`, `foundry-tools-and-holo`, `foundry-browser-apis-and-vm`); and guarded `buildPreview` / `compileTailwind` with `await workerActive` for cold-visit `.holo` publishing.
