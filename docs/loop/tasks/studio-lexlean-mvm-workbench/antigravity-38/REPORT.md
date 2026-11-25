# REPORT: studio-lexlean-mvm-workbench, antigravity-38

Lab: `antigravity`. Order: [`ORDER.md`](ORDER.md). Item: [`studio-lexlean-mvm-workbench`](../../../../roadmap/items/studio-lexlean-mvm-workbench.md) (Issue `#3939`, M7). Base: `6d8ab402e` (`ORDER.md` committed alone first at `511fa3668`). GPU spend: `$0.00`.

## What did not work

- Initial compile of [`vram_store.rs`](../../../../../web/studio/foundry/studio/core/src/vram_store.rs) failed with `E0502` (mutable borrow conflict on `&mut best` inside the candidate-selection closure plus an unused `BTreeSet` import). Replaced the closure with free helper `consider_candidate` and removed the unused import.
- Initial `Packed` and `Residual` fixture tests in [`tests/vram_store.rs`](../../../../../web/studio/foundry/studio/core/tests/vram_store.rs) and `vram_store::run_self_test` failed before completion:
  1. The initial periodic `& 0x0f` byte pattern for `Packed` was compressed more tightly by `Repeated`, so the `Packed` selector chose `Repeated`; replaced with a non-periodic LFSR nibble fixture so `Packed` wins strictly by encoded byte budget.
  2. The initial `Residual` point edits included bytes `2048`/`2049`, falling inside the middle FNV-1a fingerprint sample window (`[..8]`, `[2048..2056]`, `[4088..4096]`), preventing base literal lookup; moved test point edits outside the sample windows (`[100, 1500]` in `run_self_test` and `[13, 1024, 1500, 3999]` in `tests/vram_store.rs`).
- Initial Stage A3 unit test in [`studio_phase4a.test.mjs`](../../../../../web/studio/foundry/studio/tools/studio_phase4a.test.mjs) passed `{ outPath: tmpIdx }` instead of positional `tmpIdx` to `buildStandardsIndex(outPath)` (`TypeError: The "path" argument must be of type string`); fixed to `buildStandardsIndex(tmpIdx)`.
- Initial Chrome CDP run hit a transient cold `uor-r4:select-model` `PrismError` on `/`; an isolated CDP check verified `ensureModelLoaded('uor-r4:qwen3-0.6b')` (`cacheBackend: 'opfs'`, `sha256Verified: true`), and a clean rerun completed both `/` and `/uor-r4/studio/` without error.
- Pre-existing integration tests `web/studio/foundry/studio/core/tests/{corpus,publish,inference}.rs` reference uncommitted `../model/*.json` fixtures not present in clean git worktrees, so Cargo tests ran explicitly with `--lib --test verdant_studio --test vram_store`.

## What changed

- **Pure-integer 4 KiB geometric virtual-RAM page store in `core.wasm`:**
  - [`web/studio/foundry/studio/core/src/vram_store.rs`](../../../../../web/studio/foundry/studio/core/src/vram_store.rs) (`53,266` B, SHA-256 `a1073e73fd4120d20e1ba985a9df923a2a9e3cbbf36bc8adbebd580d3fb1e251`, `#![forbid(unsafe_code)]`, zero floats/unwraps/external deps; attributes `afflom/vRAM` `MIT OR Apache-2.0` `device/src/*`): Implements all 7 lossless 4 KiB (`PAGE = 4096`, `SIDE = 64`) representations (`Fill`, `Repeated` folded & shifted, `Sparse`, `Selector` over shared 64x64 masks, `Corrected`, `Packed` top-16 nibbles, and content-addressed `Shared`/`Residual` literal pool with sampled FNV-1a fingerprinting and `Weak<Literal>` reclamation), verified byte-for-byte (`decode == page`) prior to admission, sparse 2-level `Directory` (`GROUP = 64`, `FANOUT = 256`, `LEAF = 16,384` pages over `BTreeMap`), unaligned cross-page `write_range`/`read_range` with atomic multi-page `RollbackEntry` rollback on capacity refusal (`ERR_CAPACITY`), `discard_pages`, pure-integer `VramStats` (`savings_permille` via `u128`), and handle registry (`MAX_STORES = 16`).
  - [`web/studio/foundry/studio/core/src/lib.rs`](../../../../../web/studio/foundry/studio/core/src/lib.rs) & [`abi.rs`](../../../../../web/studio/foundry/studio/core/src/abi.rs): Export `pub mod vram_store`, binary WASM C ABI (`vram_create`, `vram_destroy`, `vram_write_page`, `vram_read_page`, `vram_write_range` with `(offset_lo, offset_hi)`, `vram_read_range`, `vram_discard_pages`, `vram_stats_json`), and `holo_run` `"vram"` JSON dispatch.
  - [`web/studio/foundry/studio/core/tests/vram_store.rs`](../../../../../web/studio/foundry/studio/core/tests/vram_store.rs) (`8,445` B, SHA-256 `f2caf8cedda84f8517d58151eb5eb137d1f25531c46dc4cfa8f60db0b60bf1b4`): 3 Rust tests verifying all 7 lossless representations, cross-page range R/W, sparse directory & discard reclamation, atomic rollback under capacity caps, and FFI handle validation.
- **Browser runtime, fallback pack backing, and curated standards index:**
  - [`web/studio/foundry/studio/shell/vram-store.mjs`](../../../../../web/studio/foundry/studio/shell/vram-store.mjs) (`9,243` B, SHA-256 `0610e5612becf6ce982b8be389eb33b8333cfbc5282ab7fccfb24b42e05d402f`) & [`shell_parse.mjs`](../../../../../web/studio/foundry/studio/tools/shell_parse.mjs): Adds `loadVramExports`, `createVramStore`, page/range helpers, and page-aligned blob allocator (`putBlob`/`getBlob`/`hasBlob`/`deleteBlob`/`listBlobs`) with sorted free-interval coalescing and `try/finally` `holo_free` scratch hygiene; registers `"vram-store.mjs": "mjs"`.
  - [`web/studio/foundry/studio/shell/inference.js`](../../../../../web/studio/foundry/studio/shell/inference.js) & [`host.js`](../../../../../web/studio/foundry/studio/shell/host.js): Exposes `vramExports` on initialized `core` and attaches `window.__uorR4.vram` (`selfTest`, `createStore`) without altering IPC `command-registry` (`368/179/310/306`).
  - [`web/studio/foundry/studio/shell/uor-v13-worker.mjs`](../../../../../web/studio/foundry/studio/shell/uor-v13-worker.mjs): Lazily backs `writtenBackend === 'memory'` pack bytes via `vram-store.mjs` (`putFallbackPack`/`takeFallbackPack`/`peekFallbackPack`/`hasFallbackPack` and `destroy()` cleanup) with zero impact on OPFS/IndexedDB paths.
  - [`scripts/studio/build-standards-index.mjs`](../../../../../scripts/studio/build-standards-index.mjs) & [`studio_phase4a.test.mjs`](../../../../../web/studio/foundry/studio/tools/studio_phase4a.test.mjs): Adds curated `vram-geometric-page-store` section (`36` total sections, `< 110 KB`) and 2 live Node/WASM verification tests.

## Measurements

- **`core.wasm`:** `1,026,141` B (SHA-256 `601cdd524a0b93fbb1c110785b54a49d79b60335b37364808f05d986c2b2f02b`, `< 2.5 MB`).
- **`standards-index.json`:** `56,551` B (`36` sections, SHA-256 `69cecf0e7e0adef3f5ecd06d1b653051276db19af83239cd6e83365506c54e92`).
- **`host.bundle.js`:** `1,061,555` B (`104` inputs, SHA-256 `99822f5524749e65affe67a4d7741805d1cdf8cc346fa9030bb496f29f6d9b65`).
- **`stamp-shell provenance` & closure:** `484` closure files verified, closure `f60694383a1e4ba8187f42e1b77fe95c3b7d88b841a557fdbb9c3f6bb1a5d806`.
- **WASM zero-matmul & zero-float audit (`uor_r4_integer_bg.wasm`, `1,289,272` B, SHA-256 `1f018be5955c034d04ecbcccc28388bca7f310b6add9a84293b448f40f3236ac`):** `ok 1..7`, `float=0`, `unclassified=0`.
- **Foundry Studio CDP E2E (`verify_foundry_studio.mjs web/studio/dist`):**
  - Root `/`: Home Chat Turn 1 (`34` chars) & Turn 2 (`126` chars), Build App `app=2` tool round-trip, Linux `6.18.7` VM, GitHub/Stitch, Custom AI API Endpoint, `Qwen3-1.7B` mount `38,380 ms` (`backend=opfs`), `TTFT=2,113 ms`, `7.87 tok/s`, `total=3,113 ms`.
  - Subpath `/uor-r4/studio/`: Home Chat Turn 1 (`34` chars) & Turn 2 (`126` chars), Build App `app=2` tool round-trip, Linux `6.18.7` VM, GitHub/Stitch, Custom AI API Endpoint, `Qwen3-1.7B` mount `37,505 ms` (`backend=opfs`), `TTFT=2,073 ms`, `7.67 tok/s`, `total=3,111 ms`.
- **GPU spend:** `$0.00` (`Running: 0 pod(s), $0/h of $8.00/h`).

## Checks run at the head

- `cargo test --locked --manifest-path web/studio/foundry/studio/core/Cargo.toml --lib --test verdant_studio --test vram_store`: **`6` `verdant_studio` passed, `3` `vram_store` passed; `0` failed**.
- `bash web/studio/build_foundry_studio.sh`: **PASS** (`core.wasm` `1,026,141` B, `standards-index.json` `56,551` B, `host.bundle.js` `1,061,555` B, `484` closure files).
- `(cd web/studio/foundry/studio/vendor/prism && node hologram.typecheck.mjs)`: **PASS**.
- `node web/studio/foundry/studio/tools/host_bundle.mjs --check` & `shell_parse.mjs`: **PASS**.
- `node --test web/studio/relay/relay.test.mjs web/studio/foundry/studio/tools/{prism_r4_route,command_ownership_registry,canonical_generation_ownership,preview_permissions,custom_api_endpoint,generation_patch,studio_phase1_3,studio_phase4a,stage3_os_github_stitch}.test.mjs`: **`67/67` PASS, `0` failed, `0` skipped**.
- `CHROME_BIN="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" node web/studio/foundry/studio/tools/command_ownership_registry_browser.mjs`: **PASS** (`commands: 368`, `handlers: 179`, `inputs: 310`, `outputs: 306`, `pageExceptions: 0`).
- `node web/studio/verify_studio_worker.mjs`: **PASS** (`ALL STUDIO WORKER CHECKS PASSED`, `remoteRequests: 0`, `saveRestoreBitIdentical: true`).
- `bash scripts/studio/runtime-files.sh --verify web/studio/dist --typed`: **PASS** (`484` closure files verified).
- `python3 scripts/audit_zero_matmul_wasm.py web/studio/pkg/uor_r4_integer_bg.wasm --serving --call-graph --tap`: **PASS** (`ok 1..7`, `float=0`, `unclassified=0`).
- `CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" node web/studio/verify_foundry_studio.mjs web/studio/dist`: **PASS** (`ALL FOUNDRY STUDIO CDP CHECKS PASSED` on `/` and `/uor-r4/studio/`).

## Skills used

- None outside standard harness and Studio verification scripts.

## Still open

- Post-report `uor-harness` checks (`check --staged`, `ratchet`, `claim-wording`, `loop report --check`, `loop pr-check`), fresh-context `pro` exact-head adversarial review (`APPROVE`), `[antigravity] uor-review v1`, CI + merge queue, and live `--typed` `gh-pages` publication (`$0.00` GPU spend).

## Plain summary

`antigravity-38` completes Stage A3 (`afflom/vRAM` integration): implements a `#![forbid(unsafe_code)]`, pure-integer, lossless 4 KiB geometric virtual-RAM page store (`vram_store.rs`, all 7 representations, sparse 2-level directory, atomic rollback, binary `vram_*` WASM exports, and `holo_run` `"vram"` dispatch) inside `core.wasm` with zero `Cargo.toml`/`Cargo.lock` or `crates/uor-r4-*` changes, wires `vram-store.mjs` + `window.__uorR4.vram` + lazy `'memory'` fallback pack storage in `uor-v13-worker.mjs`, and adds the `vram-geometric-page-store` section to `standards-index.json` (`56,551` B, `36` sections). Cargo (`6/6` + `3/3`), Node (`67/67`), worker, WASM `float=0` audit, command-registry browser, and dual-origin Chrome CDP checks all pass at `$0.00` GPU spend.
