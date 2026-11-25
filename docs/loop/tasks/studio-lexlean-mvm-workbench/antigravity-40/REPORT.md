# REPORT: studio-lexlean-mvm-workbench, antigravity-40

Lab: `antigravity`. Order: [`ORDER.md`](ORDER.md). Item: [`studio-lexlean-mvm-workbench`](../../../../roadmap/items/studio-lexlean-mvm-workbench.md) (Issue `#3939`, M7). Base: `650e86c3b` (`ORDER.md` committed alone first at `1fdb1a1a1`). GPU spend: `$0.00`.

## What did not work

- **Intentional CHARTER §3 rejection / quarantine of `afflom/vTensor` (`b0ce3f6b72ce3b12ea3081977b61cbb01b36980f`):** `afflom/vTensor` (`MIT OR Apache-2.0`) wraps GGML buffer/graph ops (`VT-01..VT-46`) over `verdant-tensor = "=2.17.0"` (`afflom/verdant-engine` rev `4654da8724f142a248b32739f1d930066e281bd5`) using `F64`/`F32`/`F16`/`BF16` floats, Berkeley SoftFloat reductions, float `RMS_NORM`/L2 ops, and `4x4` `F64` matrices. Importing it would violate CHARTER §3.1/§3.2/§3.3/§3.7, so `vTensor` and `verdant-tensor` remain strictly excluded; runtime acceleration remains `'wasm-scalar-integer'` until Stage B4 builds `+simd128` pure-integer WASM modules and updates [`scripts/audit_zero_matmul_wasm.py`](../../../../../scripts/audit_zero_matmul_wasm.py) (`0xFD` prefix instructions are still marked `unclassified` in this commit).
- **Initial Stage A5 Cargo quarantine regex matched a comment (`task-17316`):** Scanning raw [`Cargo.toml`](../../../../../Cargo.toml) matched the historical `#` comment at line 83 about D29's removal of `uor-r4-model-source` and the excluded `uor-matmul` family (`crates/uor-r4-model-source`, non-member under D29). Updating the Stage A5 test in [`studio_phase4a.test.mjs`](../../../../../web/studio/foundry/studio/tools/studio_phase4a.test.mjs) to strip `#` comments and inspect `[workspace] members`, `Cargo.lock`, and `web/studio/foundry/studio/core/Cargo.toml` resolved the false positive cleanly (`71/71` pass on rebuild).

## What changed

- **Quarantine & pure-integer WASM SIMD128 roadmap:**
  - [`docs/integration/vtensor-quarantine-and-wasm-simd.md`](../../../../../docs/integration/vtensor-quarantine-and-wasm-simd.md): Documents the verified `afflom/vTensor` audit (`codex/vtensor-implementation` `b0ce3f6b72ce3b12ea3081977b61cbb01b36980f`), the binding CHARTER §3 quarantine boundary, and the Stage B4 pure-integer WASM SIMD128 acceleration plan (integer-only `0xFD` opcode allowlist + `f32x4.*`/`f64x2.*` rejection in `audit_zero_matmul_wasm.py`, `uor-foundry-v13-wasm` & `vram_store.rs` `core::arch::wasm32` integer kernels, bit-identical scalar/SIMD oracle per §3.7/D85, and runtime dispatch over `vram-store.mjs`).
- **Studio runtime WASM SIMD128 capability probe:**
  - [`web/studio/foundry/studio/shell/uor-r4-runtime.mjs`](../../../../../web/studio/foundry/studio/shell/uor-r4-runtime.mjs): Adds `WASM_INT_SIMD128_PROBE` (64-byte pure-integer `v128.const 0` x2 + `i32x4.dot_i16x8_s` `0xfd 0xba 0x01` module, zero floats), exports cached `detectWasmCapabilities(opts)` (testing `WebAssembly.validate`, `BigInt64Array`, `SharedArrayBuffer`, `Atomics.wait`, `crossOriginIsolated`, reporting `activeIntegerKernel: 'wasm-scalar-integer'`, `plannedSimdKernel: 'wasm-simd128-integer-b4'`, `vtensorQuarantined: true`), and surfaces `wasmCapabilities` in `getStatus()`.
  - [`web/studio/foundry/studio/shell/host.js`](../../../../../web/studio/foundry/studio/shell/host.js): Exposes `window.__uorR4.getWasmCapabilities` (`uorR4.detectWasmCapabilities`) without altering IPC handlers (`368/179/310/306`) or `FOUNDRY_CHAT_SYSTEM_PROMPT`.
- **Standards index, regenerated Studio outputs & tests:**
  - [`scripts/studio/build-standards-index.mjs`](../../../../../scripts/studio/build-standards-index.mjs): Appends `vtensor-quarantine-and-integer-simd` (`38` total sections, `59,009` B `< 110 KB`).
  - [`web/studio/foundry/studio/tools/studio_phase4a.test.mjs`](../../../../../web/studio/foundry/studio/tools/studio_phase4a.test.mjs): Relaxes A4 exact `37` count to `>= 37` and adds 2 Stage A5 tests checking `detectWasmCapabilities()`, `getStatus().wasmCapabilities`, `buildStandardsIndex` (`38` sections `< 110 KB`), `host.js` exposure, `docs/integration/vtensor-quarantine-and-wasm-simd.md`, and `[workspace] members` + `Cargo.lock` + `core/Cargo.toml` quarantine.

## Measurements

- **`standards-index.json`:** `59,009` B (`38` sections, SHA-256 `7a544e9a93e9981b7cf10548b5148300e3899980016f151b544499e59455e898`).
- **`host.bundle.js`:** `1,106,127` B (SHA-256 `46ba914fdc697af8a186df6e66077a7cc696f4b3280af1d10715db2a98ab3512`).
- **`core.wasm`:** `1,033,712` B (SHA-256 `c3bbdbd959d3ea798cfafdd5b21cb523f63c2ebb93ae11c45bd696370978a761`).
- **`manifest.json`:** `62,692` B (SHA-256 `4554e2f28a6ad71a92fc148de032484885a3831310ff91cacec902315d9ff702`, `485` closure files).
- **`uor-r4-runtime.mjs`:** `30,447` B (SHA-256 `97a31efc354fa7bd7fc0c7c4c8edad5f5dc014335f492cf8387b79873088236c`).
- **WASM zero-matmul & zero-float audit (`uor_r4_integer_bg.wasm`, `1,289,272` B, SHA-256 `1f018be5955c034d04ecbcccc28388bca7f310b6add9a84293b448f40f3236ac`):** `ok 1..7`, `float=0`, `unclassified=0`.
- **Headless Chrome `window.__uorR4.getWasmCapabilities()` & `getStatus().wasmCapabilities`:** Both returned `{"wasmSupported":true,"simd128IntegerSupported":true,"bigInt64ArraySupported":true,"sharedArrayBufferSupported":false,"atomicsSupported":true,"crossOriginIsolated":false,"activeIntegerKernel":"wasm-scalar-integer","plannedSimdKernel":"wasm-simd128-integer-b4","vtensorQuarantined":true}`.
- **Foundry Studio CDP E2E (`verify_foundry_studio.mjs web/studio/dist`):**
  - Root `/`: Home Chat Turn 1 (`34` chars) & Turn 2 (`126` chars), Build App `app=2` tool round-trip, Linux `6.18.7`, GitHub/Stitch (`githubPushSha: 7dd5deb7`), Custom AI API Endpoint, `Qwen3-1.7B` mount `37,690 ms` (`backend=opfs`), `TTFT=2,036 ms`, `7.71 tok/s`, `total=3,071 ms`.
  - Subpath `/uor-r4/studio/`: Home Chat Turn 1 (`34` chars) & Turn 2 (`126` chars), Build App `app=2` tool round-trip, Linux `6.18.7`, GitHub/Stitch, Custom AI API Endpoint, `Qwen3-1.7B` mount `38,922 ms` (`backend=opfs`), `TTFT=2,043 ms`, `7.86 tok/s`, `total=3,050 ms`.
- **GPU spend:** `$0.00` (`Running: 0 pod(s), $0/h of $8.00/h`).

## Checks run at the head

- `bash web/studio/build_foundry_studio.sh`: **PASS**.
- `(cd web/studio/foundry/studio/vendor/prism && node hologram.typecheck.mjs)`: **PASS**.
- `node web/studio/foundry/studio/tools/host_bundle.mjs --check` & `shell_parse.mjs`: **PASS**.
- `node --test web/studio/relay/relay.test.mjs web/studio/foundry/studio/tools/{prism_r4_route,command_ownership_registry,canonical_generation_ownership,preview_permissions,custom_api_endpoint,generation_patch,studio_phase1_3,studio_phase4a,stage3_os_github_stitch}.test.mjs`: **`71/71` PASS, `0` failed, `0` skipped**.
- `node web/studio/verify_studio_worker.mjs`: **PASS** (`ALL STUDIO WORKER CHECKS PASSED`, `remoteRequests: 0`, `saveRestoreBitIdentical: true`).
- `bash scripts/studio/runtime-files.sh --verify web/studio/dist --typed`: **PASS** (`485` closure files verified).
- `python3 scripts/audit_zero_matmul_wasm.py web/studio/pkg/uor_r4_integer_bg.wasm --serving --call-graph --tap`: **PASS** (`ok 1..7`, `float=0`, `unclassified=0`).
- `CHROME_BIN="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" node web/studio/foundry/studio/tools/command_ownership_registry_browser.mjs`: **PASS** (`commands: 368`, `handlers: 179`, `inputs: 310`, `outputs: 306`, `pageExceptions: 0`).
- `CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" node web/studio/verify_foundry_studio.mjs web/studio/dist`: **PASS** (`ALL FOUNDRY STUDIO CDP CHECKS PASSED` on `/` and `/uor-r4/studio/`).
- Headless Chrome `window.__uorR4.getWasmCapabilities()` & `window.__uorR4.getStatus().wasmCapabilities` CDP check: **PASS** (`simd128IntegerSupported: true`, `activeIntegerKernel: "wasm-scalar-integer"`, `vtensorQuarantined: true`).

## Skills used

- None outside standard harness and Studio verification scripts.

## Still open

- Post-report `uor-harness` checks, PR creation, fresh-context `pro` exact-head adversarial review (`APPROVE`), `[antigravity] uor-review v1`, CI + `loop pr-check`, squash-merge, and live `--typed` `gh-pages` Studio deploy (`$0.00` GPU spend).

## Plain summary

`antigravity-40` completes Stage A5 (and all 5 Phase A integration stages) at `$0.00` GPU spend: audits and formally quarantines `afflom/vTensor` (`b0ce3f6b`, floating-point GGML backend over `verdant-tensor`) outside UOR-R4 under CHARTER §3, publishes the Stage B4 pure-integer WASM SIMD128 roadmap (`docs/integration/vtensor-quarantine-and-wasm-simd.md`), adds a 64-byte zero-float `i32x4.dot_i16x8_s` runtime capability probe (`detectWasmCapabilities()`) to `uor-r4-runtime.mjs` / `getStatus()` / `window.__uorR4.getWasmCapabilities`, appends section #38 to `standards-index.json` (`59,009` B), and passes all build, `71/71` Node tests, worker, `float=0` WASM audit, command-registry (`368/179/310/306`), and dual-origin Chrome CDP checks.
