# REPORT for Foundry Web Studio Linux 6.18.7 VM, Stitch Mesh & Browser-Native GitHub (`antigravity-12`)

Lab: antigravity. Item: [studio-lexlean-mvm-workbench](../../../../roadmap/items/studio-lexlean-mvm-workbench.md) (#3939). Base: `7b74734fc` (following D90 Stage 2 PR #4192).

## What did not work

- `web/studio/foundry/studio/shell/v86/libv86.js` `N.prototype.SearchPath` returns `name: a[f]` where loop index `f === a.length`, leaving `info.name === undefined` on found paths. Fixed `delete9pFile` in `linux-vm-host.mjs` to derive `fileName` explicitly from `clean.split('/').pop()` before calling `fs9p.Unlink(info.parentid, fileName)`.
- Mounting `host9p` (`virtio-9p`) twice simultaneously on `/workspace` and `/mnt` risks `-EBUSY` on v86's single virtqueue; fixed `setupCmd` in `linux-vm-host.mjs` to mount `host9p` once on `/mnt` and bind-mount or symlink `/workspace -> /mnt`.
- First multi-origin run of `web/studio/verify_foundry_studio.mjs` shared a single `mockGitHub` instance across `/` and `/uor-r4/studio/`, causing the `/uor-r4/studio/` clone check to observe the `"hello v2 from studio"` commit pushed during the `/` run (`Clone content mismatch`). Fixed by giving each isolated browser origin its own fresh `mockGitHub` instance.
- Second CDP run hit `A V13 generation turn is already active` on `/uor-r4/studio/` because `verify_foundry_studio.mjs` called `chat:cancel` after `promote-to-studio` and immediately submitted the next Home Build App prompt while `uor_foundry_v13_wasm` was unwinding the canceled turn chunk in the worker. Added a 1.5 s settle delay in `verify_foundry_studio.mjs` after `chat:cancel`.
- No edits touched `crates/**`, `src-tauri/**`, `.github/**`, or owner-paths, and no binary files were committed (§3.13).

## What changed

- **Real Linux 6.18.7 VM (`v86` + `host9p` `/workspace` sync + MVM toggle):**
  - Created [`web/studio/foundry/studio/shell/linux-vm-host.mjs`](../../../../web/studio/foundry/studio/shell/linux-vm-host.mjs) loading `v86/libv86.js` dynamically via `<script>` (`globalThis.V86`), booting `v86.wasm` + `seabios.bin` + `vgabios.bin` + `images/buildroot-bzimage.bin` (`console=tty0 console=ttyS0,115200 rdinit=/init nomodeset`), bridging `ttyS0` <-> xterm.js, mounting `host9p` on `/mnt` with `/workspace -> /mnt`, performing bidirectional IndexedDB <-> `/workspace` 9p file sync (`syncWorkspaceToVm` / `syncVmToWorkspace` + `9p-write-end` debounced sync + `applyPrismTags`), and routing `net0-send`/`net0-receive` Ethernet frames to Stitch.
  - Multiplexed `terminal:{open,close,kill,write,resize,serialize}` and added `terminal:{get-runtime,set-runtime}` + `linux:{status,sync-workspace}` in [`web/studio/foundry/studio/shell/host.js`](../../../../web/studio/foundry/studio/shell/host.js), wiring the `linux_exec` AI tool to real Linux 6.18.7 (`mvm_exec` and `RV64IMAC MVM` toggle preserved).
  - Patched `src/components/chat/TerminalEscapeBanner.tsx` and `src/components/chat/TerminalPanel.tsx` via [`web/studio/foundry/studio/vendor/prism/hologram.screens.mjs`](../../../../web/studio/foundry/studio/vendor/prism/hologram.screens.mjs) to expose the `Linux 6.18.7` | `RV64IMAC MVM` toggle in the terminal banner.
- **Stitch Networking & `afflom/me` Integration:**
  - Created [`web/studio/foundry/studio/shell/stitch-network.mjs`](../../../../web/studio/foundry/studio/shell/stitch-network.mjs) implementing Ed25519 `stitch.signal/1` signing/verification/replay protection, opt-in `BroadcastChannel` + WebRTC (`joinChannel`, `disconnect`, zero external requests on boot/reload), NE2000 frame forwarding, and `stitch://<peer>/<path>` fetch (`stitch://local/...` + connected peers).
  - Created [`web/studio/foundry/studio/shell/app.json`](../../../../web/studio/foundry/studio/shell/app.json) (`afflom/me` app-store manifest) and wired `stitch:{status,connect,disconnect}`, `stitch_fetch` (`stitch://`), `stitch_peer_status`, and the strict-origin-allowlisted `?embed=me` `uor-workspace-bridge/1` `postMessage` bridge (`ping`, `get-status`, `list-apps`, `open-app`, `sync-workspace`) in `host.js`.
- **Browser-Native GitHub + ChaCha20-Poly1305 Vault & UI:**
  - Created [`web/studio/foundry/studio/shell/github-vault.mjs`](../../../../web/studio/foundry/studio/shell/github-vault.mjs) sealing GitHub PATs in IndexedDB `refs["vault:github:credentials"]` via `core.wasm` ChaCha20-Poly1305 (`core.seal`/`core.open`) with zero plaintext persistence in `localStorage` or `window.__host`.
  - Created [`web/studio/foundry/studio/shell/github-client.mjs`](../../../../web/studio/foundry/studio/shell/github-client.mjs) implementing REST v3 & Git Data API (`connect`, `disconnect`, `listRepos`, `getRepoBranches`, `isRepoAvailable`, `createRepo`, `cloneRepoFromUrl`, `linkRepo`, `unlinkRepo`, `diff`, `pull`, and CAS `push` with `force: false` + conflict detection).
  - Implemented [`web/studio/foundry/studio/vendor/prism/hologram.GitHubIntegration.tsx`](../../../../web/studio/foundry/studio/vendor/prism/hologram.GitHubIntegration.tsx) and [`web/studio/foundry/studio/vendor/prism/hologram.GitHubConnector.tsx`](../../../../web/studio/foundry/studio/vendor/prism/hologram.GitHubConnector.tsx), registered via [`web/studio/foundry/studio/vendor/prism/vite.shell.config.mts`](../../../../web/studio/foundry/studio/vendor/prism/vite.shell.config.mts) and [`web/studio/foundry/studio/vendor/prism/hologram.typecheck.mjs`](../../../../web/studio/foundry/studio/vendor/prism/hologram.typecheck.mjs).
  - Registered new/promoted channels in [`web/studio/foundry/studio/shell/command-registry-data.mjs`](../../../../web/studio/foundry/studio/shell/command-registry-data.mjs) (`363` total, `146` adapters) and wired `github:*` IPC handlers and all 5 `github_*` AI tools in `host.js`.
- **Packaging, Unit Tests & 8-Check CDP E2E:**
  - Updated [`web/studio/foundry/studio/tools/shell_parse.mjs`](../../../../web/studio/foundry/studio/tools/shell_parse.mjs), [`web/studio/foundry/studio/tools/command_ownership_registry.test.mjs`](../../../../web/studio/foundry/studio/tools/command_ownership_registry.test.mjs), [`web/studio/build_foundry_studio.sh`](../../../../web/studio/build_foundry_studio.sh), [`scripts/studio/runtime-files.sh`](../../../../scripts/studio/runtime-files.sh), [`scripts/tests/test_typed_runtime.py`](../../../../scripts/tests/test_typed_runtime.py), [`web/studio/verify_foundry_studio.mjs`](../../../../web/studio/verify_foundry_studio.mjs), and created [`web/studio/foundry/studio/tools/stage3_os_github_stitch.test.mjs`](../../../../web/studio/foundry/studio/tools/stage3_os_github_stitch.test.mjs).

## Measurements

- Shell closure (`web/studio/dist/manifest.json`): `482` closure files (`485` staged files total in `web/studio/dist/`), `71.15 MiB` total closure (`< 128 MiB` `shell-cache.js` cap), max single file `11.59 MiB` (`< 32 MiB` / `100 MB` caps), closure sha256 `fe5a57cfb585054814a589efb98341bed44b4ef297dddc7210847d9ce030a7c4`.
- `host.bundle.js`: `102` inputs, `1,009,437` bytes, sha256 `61dadddffd1efc0bd99d13e2848270d6feb2e111448ead817e3eee9b00b85c63`.
- Command Registry: `363` total entries (`146` adapters, `310` `imported-renderer` inputs, `306` `imported-renderer` outputs).
- Linux 6.18.7 VM (`v86`): `uname -sr` reported `Linux 6.18.7`, `/workspace` synced bidirectionally with Studio IndexedDB (`from-linux-618` read back via `read-app-file`) on both `/` and `/uor-r4/studio/`.
- Browser-native GitHub CDP check: encrypted `refs["vault:github:credentials"]` confirmed absent of plaintext PAT in raw IndexedDB and `localStorage`; CAS push commit SHA `7dd5deb7398eee85389535788fe3316cc3ae5e08` (`force: false`) verified on both `/` and `/uor-r4/studio/`.
- Stitch & `afflom/me`: Ed25519 peer IDs (`key-H0ytz2JSItsX1UPyOL1XGSwE3ZlZX4ZiJDBUMUl9PYE` on `/`, `key-PrvM8YR-uuO74WID0KURUt8mGfmUKqbncEBjaVeCngM` on `/uor-r4/studio/`), `stitch.signal/1`, `app.json`, and `?embed=me` `uor-workspace-bridge/1` postMessage bridge verified.

## Checks run at the head

- `bash web/studio/build_foundry_studio.sh`: built `web/studio/dist` (`485` files, `482` closure files, `71.15 MiB` total).
- `node web/studio/verify_foundry_studio.mjs web/studio/dist`: printed `ALL FOUNDRY STUDIO CDP CHECKS PASSED` across both `/` and `/uor-r4/studio/` (`8/8` checks including zero external requests on boot/reload, `UORR4V13` OPFS mount + Stitch XOR recovery `7fc2cebf361a`, Home Chat + Promote, Home Build App + `<tool_call>`/`<tool_response>`, `<prism-write>` + MVM CoW reload survival, Linux 6.18.7 `host9p` `/workspace` bidirectional sync + runtime toggle, encrypted-at-rest GitHub clone/diff/CAS-push/conflict/pull, and Stitch `app.json` + `?embed=me` bridge).
- `node web/studio/foundry/studio/tools/host_bundle.mjs --check`: `102` inputs, `1,009,437` bytes passed.
- `node web/studio/verify_studio_worker.mjs`: printed `ALL STUDIO WORKER CHECKS PASSED` (`remoteRequests: 0`).
- `node web/studio/foundry/studio/tools/shell_parse.mjs`: every shell script parsed cleanly under its browser module/classic goal.
- `node --test web/studio/foundry/studio/tools/command_ownership_registry.test.mjs web/studio/foundry/studio/tools/prism_r4_route.test.mjs web/studio/foundry/studio/tools/stage3_os_github_stitch.test.mjs`: `14/14` passed (`0` failures).
- `cd web/studio/foundry/studio/vendor/prism && node hologram.typecheck.mjs`: passed (`0` added TS errors over upstream `28`, `47,905 ms`).
- `python3 -m unittest scripts/tests/test_typed_runtime.py scripts/tests/test_tauri_runtime.py scripts/tests/test_release_served_forward_gate.py`: `18` tests ran in `129.783 s` (`OK`).
- `python3 scripts/audit_zero_matmul_wasm.py --serving web/studio/dist/pkg/uor_r4_integer_bg.wasm`: `7/7` symbols clean within stated scope.
- `uor-harness ratchet d23` (`4451`), `uor-harness ratchet d25` (`93`), `uor-harness ratchet d32` (`31`), `uor-harness claim-wording`, and `uor-harness check --staged`: passed.

## Skills used

- none outside standard git and `uor-harness` loop workflow.

## Still open

- Stage 4 live publish (`bash scripts/studio/build-and-publish.sh --target gh-pages --push --yes`) and production smoke check on `https://uor-foundation.github.io/uor-r4/studio/` after this Stage 3 PR merges to `main`.

## Plain summary

Completed Stage 3 of the Foundry Web Studio overhaul: booted real x86 Linux 6.18.7 in browser via v86 with bidirectional `/workspace` 9p <-> IndexedDB sync alongside an in-UI Linux/RV64IMAC MVM toggle, added opt-in Ed25519 `stitch.signal/1` networking + `afflom/me` `app.json` & `?embed=me` `postMessage` integration, wired real browser-native GitHub REST/Git Data clone/diff/pull/CAS-push backed by `core.wasm` ChaCha20-Poly1305 encrypted-at-rest credential storage, and passed all 8 Chrome CDP E2E, unit, typecheck, packaging, audit, and harness gates on both `/` and `/uor-r4/studio/`.
