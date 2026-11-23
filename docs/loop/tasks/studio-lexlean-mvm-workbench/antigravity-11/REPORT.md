# REPORT for Foundry Web Studio UOR-R4 V13, 16-Tool Webharness & Home Chat (`antigravity-11`)

Lab: antigravity. Item: [studio-lexlean-mvm-workbench](../../../../roadmap/items/studio-lexlean-mvm-workbench.md) (#3939). Base: `f922fc149` (following D90 `antigravity-10` PR #4189 weight publication `3b04cd460735af679d912ce749e6e4bb2bccc0b0` and Stage 1 WASM publication `127e954f113b1cac398fb494d9002332138afc70` on `Casey-allard/lexlean-r4`).

## What did not work

- Initial `verify_foundry_studio.mjs` CDP runs caught four real integration bugs before passing:
  1. `lookupStandards` in `web/studio/foundry/studio/shell/host.js` searched `sec.body`, whereas `build-standards-index.mjs` emits `sec.content`, `sec.tags`, and `sec.topic`, causing `standards:lookup` (`softmax`) to return `0` matches. Fixed `lookupStandards` to search `sec.content`, `sec.tags`, `sec.topic`, `sec.summary`, `sec.id`, `sec.title`, and `sec.source`.
  2. `verify_foundry_studio.mjs` timed out on `Page.reload` when reloading mid-stream while Run 5 V13 WASM inference was still running, and used wrong field names (`stitch.sha256` instead of `stitch.recoveredSha256` / `stitch.expectedSha256`) and wrong actor subscription envelope (`chat-stream:subscribe` instead of `distributed-machine:subscribe` with `protocolVersion: 1`). Fixed the script to quiesce active streams via `distributed-machine:subscribe` (`chat_stream`) and assert full `<tool_call>` -> `<tool_response>` settlement before reload.
  3. Staging Run 4's `catalog.mjs` output (`models/m1-discrete-trunk-seed-1.uorlut.audit.json`) inside `web/studio/dist/models/` caused `test_prepare_verifies_pinned_runtime`, `test_pages_stages_trained_models_and_rejects_unexpected_files`, and `test_studio_stages_only_a_receipted_trained_artifact` (`3` of `18` Python tests) to fail with `Unexpected model artifact` when replacing `models.json` from a `--trained-manifest` or pinned archive. Fixed `scripts/stage-studio-site.sh`, `scripts/studio/prepare-tauri-runtime.sh`, and `web/studio/build_foundry_studio.sh` to clear stale `models/` before regenerating `models.json`.
  4. `audit_zero_matmul_wasm.py --serving` passes all `7/7` symbols (`mul`/`div`/`float=0` except M1 integer stack mul/div) on `web/studio/dist/pkg/uor_r4_integer_bg.wasm`, whereas `v13/uor_foundry_v13_wasm_bg.wasm` exposes `v13_*` entrypoints instead of `stack::*` and is verified separately by Stage 1's `eval_foundry_v13.py` WAT scanner (`49` inference functions scanned, `compute_float_ops: 0`).
- **Stage 3 deferred capabilities (expected for `antigravity-11`):**
  - `linux_exec` currently delegates to the RV64IMAC MVM sandbox (`runtime: "rv64imac-mvm"` fallback); full v86 Linux 6.18.7 VM + `host9p` `/workspace` lands in Stage 3 (`antigravity-12`).
  - `github_status`, `github_list_repos`, `github_clone`, `github_pull`, and `github_push` return explicit `"not connected"` errors until Stage 3 wires the browser vault and GitHub REST/Git Data API client.
  - `stitch_fetch` handles `https:` / same-origin URLs cleanly while refusing `stitch://` peer URLs until Stage 3 adds `stitch.signal/1` WebRTC transport.

## What changed

- **Real UOR-R4 V13 WASM runtime & catalog (zero dummy models):**
  - [`web/studio/foundry-assets.lock.json`](../../../../web/studio/foundry-assets.lock.json): added SHA-256-locked entries for `v13/uor_foundry_v13_wasm.js`, `v13/uor_foundry_v13_wasm_bg.wasm`, and `afflom/stitch` v86/Buildroot assets (`58` total verified assets).
  - [`scripts/studio/catalog.mjs`](../../../../scripts/studio/catalog.mjs) & [`web/studio/foundry/studio/shell/chat-model-route.mjs`](../../../../web/studio/foundry/studio/shell/chat-model-route.mjs): removed `synthetic-seed-5` and `foundry:reader` from `models.json` and active provider routes; set `uor-r4:qwen3-0.6b-foundry` (`UORR4V13`, `primary: true`) as default alongside pinned M1 `m1-discrete-trunk-seed-1` and local `.uorlut`/`.d11` upload.
  - [`web/studio/foundry/studio/shell/uor-v13-worker.mjs`](../../../../web/studio/foundry/studio/shell/uor-v13-worker.mjs) & [`web/studio/foundry/studio/shell/uor-r4-runtime.mjs`](../../../../web/studio/foundry/studio/shell/uor-r4-runtime.mjs): implemented OPFS/IndexedDB pack caching, Stitch 2-of-3 XOR parity recovery (`v13_stitch_recover_pair`, `testStitchRecover`), `?v13Mirror=` override support, `uor-r4:progress` notifications, and streaming `generate_v13`.
- **16-tool webharness, Standards index & Home Chat mode:**
  - [`scripts/studio/build-standards-index.mjs`](../../../../scripts/studio/build-standards-index.mjs): builds `standards-index.json` (`28` sections, `45,483` B) covering Charter, AGENTS, Decisions D80–D90, `r4/spec.json`, `FoundrySpecification.lex.tex`, LexLean, PrismPM, Stitch, and V13 runtime.
  - [`web/studio/foundry/studio/shell/r4-agent-loop.mjs`](../../../../web/studio/foundry/studio/shell/r4-agent-loop.mjs) & [`web/studio/foundry/studio/shell/host.js`](../../../../web/studio/foundry/studio/shell/host.js): wired the verbatim `FOUNDRY_SYSTEM_PROMPT` and multi-round `<tool_call>`/`<tool_response>` loop across all 16 tools, fixed `get-env-vars` (`UOR_R4_WASM`), `create-chat` object argument handling, `first-prompt:{commit-creation,cancel-creation}`, `<prism-write>` application + preview refresh on `UOR_R4_PROVIDER` turns, `standards:lookup`, `uor-r4:test-stitch-recover`, and persistent `home-chat:{history,send,cancel,clear,promote-to-studio}`.
  - [`web/studio/foundry/studio/shell/command-registry-data.mjs`](../../../../web/studio/foundry/studio/shell/command-registry-data.mjs), [`web/studio/foundry/studio/shell/sw.template.js`](../../../../web/studio/foundry/studio/shell/sw.template.js), [`web/studio/foundry/studio/tools/shell_parse.mjs`](../../../../web/studio/foundry/studio/tools/shell_parse.mjs), [`web/studio/foundry/studio/tools/command_ownership_registry.test.mjs`](../../../../web/studio/foundry/studio/tools/command_ownership_registry.test.mjs): registered `home-chat`, `standards:lookup`, and `uor-r4:test-stitch-recover` (`347` commands, `124` adapters).
  - [`web/studio/foundry/studio/vendor/prism/hologram.ModelPicker.tsx`](../../../../web/studio/foundry/studio/vendor/prism/hologram.ModelPicker.tsx), [`web/studio/foundry/studio/vendor/prism/hologram.screens/HomeChatSurface.tsx`](../../../../web/studio/foundry/studio/vendor/prism/hologram.screens/HomeChatSurface.tsx), [`web/studio/foundry/studio/vendor/prism/hologram.screens.mjs`](../../../../web/studio/foundry/studio/vendor/prism/hologram.screens.mjs): removed dummy `local` provider from UI picker, added hydration progress display, and added the on-page `Chat` | `Build App` toggle + Home Chat thread + **"Build this in Studio →"** promotion flow.
- **Build, staging & verification fixes:**
  - [`web/studio/build_foundry_studio.sh`](../../../../web/studio/build_foundry_studio.sh), [`scripts/studio/runtime-files.sh`](../../../../scripts/studio/runtime-files.sh), [`scripts/stage-studio-site.sh`](../../../../scripts/stage-studio-site.sh), [`scripts/studio/prepare-tauri-runtime.sh`](../../../../scripts/studio/prepare-tauri-runtime.sh), [`web/studio/verify_foundry_studio.mjs`](../../../../web/studio/verify_foundry_studio.mjs), [`web/studio/.gitignore`](../../../../web/studio/.gitignore).

## Measurements

- Primary catalog model: `uor-r4:qwen3-0.6b-foundry` (`UORR4V13`, `500,760,064` B, `container_sha256: 789333898aed75c3be0f1db85a4da5b50bb1067481c37a79af38c605b4488d61`), cached in OPFS with `float_ops = 0`, `dense_matmul_ops = 0`, `n_layers = 28`, `d_model = 1024`, `vocab = 151936`.
- Stitch 2-of-3 XOR recovery (`groupIndex: 0`): recovered SHA-256 `7fc2cebf361afa397f97c84d470f4e1ad69c76eaca32514a13da172ac2f24acc`.
- Standards index (`standards-index.json`): `28` sections (`45,483` B); Command Registry: `347` entries (`124` adapters).
- Studio bundle: `479` staged files in `web/studio/dist/`, `host.bundle.js` (`98` inputs, `958,738` B), zero `synthetic-seed-5` or `foundry:reader` provider cards.
- Home Chat streamed `277` chars on `/` with `0` apps created prior to clicking **"Build this in Studio →"**; Home Build App launched `create-app` (`App #2`) and executed a Run 5 `<tool_call>` (`workspace_list`) + `<tool_response>` loop on Chromium (`/` and `/uor-r4/studio/`).

## Checks run at the head

- `node web/studio/foundry/studio/tools/shell_parse.mjs` and `node --test web/studio/foundry/studio/tools/command_ownership_registry.test.mjs` (`6/6` tests passed; `347` entries, `124` adapters).
- `cd web/studio/foundry/studio/vendor/prism && node hologram.typecheck.mjs` (`0` added TS errors over upstream `28`, `37.6` s) and `node web/studio/foundry/studio/tools/host_bundle.mjs` (`98` inputs, `958,738` B).
- `bash web/studio/build_foundry_studio.sh` built `479` files in `web/studio/dist/`.
- `node web/studio/verify_studio_worker.mjs` passed (`engine: uor-r4-integer/serving-wasm`, `remoteRequests: 0`).
- `node web/studio/verify_foundry_studio.mjs web/studio/dist` passed across both `/` and `/uor-r4/studio/` using local pack mirror (`?v13Mirror=`):
  - Boot zero external requests and zero console/page exceptions; sole provider `["uor-r4"]`, models `["uor-r4:qwen3-0.6b-foundry", "uor-r4:m1-discrete-trunk-seed-1"]`, `standards:lookup` (`softmax`) matched > 0.
  - Real Run 5 `UORR4V13` WASM mounted with OPFS cache (`500,760,064` B, `sha256_verified: true`, `float_ops: 0`) and Stitch 2-of-3 XOR recovery verified group-0 (`7fc2cebf361afa397f97c84d470f4e1ad69c76eaca32514a13da172ac2f24acc`).
  - Home Chat stayed on `/` with `0` apps created (`277` chars streamed); **"Build this in Studio →"** promoted to App #1 (`#/chat?id=1&appId=1`); Home Build App launched `create-app` (`App #2`) with real Run 5 `<tool_call>` (`workspace_list`) + `<tool_response>` execution, `<prism-write>` commit, MVM `riscv64` execution, and persistence across full `Page.reload`.
- `python3 -m unittest scripts/tests/test_typed_runtime.py scripts/tests/test_tauri_runtime.py scripts/tests/test_release_served_forward_gate.py`: `18` tests ran in `117.389` s with `0` failures.
- `python3 scripts/audit_zero_matmul_wasm.py --serving web/studio/dist/pkg/uor_r4_integer_bg.wasm`: `7/7` symbols clean (`mul`/`div`/`float=0` except M1 integer stack mul/div).
- `uor-harness ratchet d23` (`4451`), `uor-harness ratchet d25` (`93`), `uor-harness ratchet d32` (`31`), `uor-harness check` (`0` errors), and `uor-harness claim-wording` passed.

## Skills used

- none outside standard git and `uor-harness` loop workflow.

## Still open

- Re-run `uor-harness loop pr-check --local` on the committed branch, obtain fresh-context exact-head `VERDICT: APPROVE` review, post `[antigravity] uor-review v1`, confirm GitHub CI and merge queue for Stage 2, and then implement Stage 3 (`antigravity-12`) + Stage 4 live publish.

## Plain summary

Replaced all dummy Studio models (`synthetic-seed-5`, `foundry:reader`) with the real pure-integer `UORR4V13` Qwen3-0.6B Foundry engine (`OPFS` cache + Stitch 2-of-3 XOR parity recovery), wired all 16 webharness tools and `<prism-write>` commits alongside an offline `standards-index.json` lookup, fixed `create-app` / `create-chat` / `first-prompt` lifecycle bugs, and shipped on-page Home Chat with one-click promotion into Studio, verified end-to-end in headless Chrome across both `/` and `/uor-r4/studio/`.
