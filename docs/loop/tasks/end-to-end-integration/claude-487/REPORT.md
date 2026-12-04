# REPORT: end-to-end-integration, claude-487 (CI gate for the `uor-r4-integer` serving builds): **`main` already builds both named targets (fixed by claude-486, #4476). This PR adds the missing CI job. No source change.**

Lab: claude. Date: 2026-12-04 (UTC). Order: [ORDER.md](ORDER.md).

## What did not work, first

- **[claude] There was nothing left to fix in the source.** The request listed 17 errors at `e2e248857`. On `96e5d861` (main after #4476) none remain, so this unit writes no Rust.
- **[claude] The new workflow has not run on GitHub yet.** It was checked here by running each of its commands, and the YAML parses. Its first real run is on this PR, because the PR changes the workflow file, which is in its own path filter.
- **[claude] Not run:** the full `web/studio/build_foundry_studio.sh` (needs npm assets, wasm-pack and the Foundry binary fetch), `wasm-pack` itself, and `web/studio/verify_butterfly_v4_parity.mjs`. The CI job compiles the same cargo target `build_serve_wasm.sh` builds (`reader-serving,butterfly-v4-serving`, `-simd128`) without wasm-bindgen packaging, so a `wasm-bindgen`-only failure would not be caught. The parity re-run is left to a unit that has the tokenizer artifact and a browser.
- **[claude] Bare `chat-client` (without a client feature that adds native-vector or count-runtime) is not in the check loop; not tested here.** A fresh review found it.
- **[claude] The "driver-source hash pin"** note was not applicable: no discrete driver file changed.
- **[claude] The `home-release-dev` undeclared feature warning from claude-486's REPORT is still there**, and the job does not deny warnings.

## What changed

`.github/workflows/serving.yml`, modelled on `discrete.yml`: runs on PRs touching `uor-r4-integer`, `uor-r4-tokenizer`, `uor-r4-native-vector`, `uor-r4-vision`, `crates/uor-r4-discrete/**` (the count and reader runtime crates compile the parent crate's `src/`), `third_party/arrayref`, `build_serve_wasm.sh`, `Cargo.toml`, `Cargo.lock` or `rust-toolchain.toml`. Advisory (no ruleset requires it), no merge-group run. Steps:

1. `cargo build --release --locked -p uor-r4-integer --features chat-client,butterfly-v4-client --bin uor-chat`
2. wasm32 library build with `reader-serving,butterfly-v4-serving` and `RUSTFLAGS=-C target-feature=-simd128`
3. `cargo check --lib --bins` for each of `serving-wasm`, `reader-serving`, `p1-count-serving`, `butterfly-v4-serving`, `butterfly-v4-client`, `p4-only-client`, `butterfly-v3-client`
4. `cargo test --lib --bins` with the four serving features

## Measurements (Linux container, toolchain 1.97.1, `main` at `96e5d861`)

| Check | Result |
|---|---|
| `build --release --locked -p uor-r4-integer --features chat-client,butterfly-v4-client --bin uor-chat` | ok, 32 s warm |
| wasm32 lib build, `reader-serving,butterfly-v4-serving`, `-simd128` | ok, 48 s cold |
| `check --lib --bins` for the seven features above | 0 errors each |
| `test --lib --bins`, four serving features | 816 + 1 + 1 + 6 + 8 + 9 + 16 passed, 0 failed, 1 ignored |
