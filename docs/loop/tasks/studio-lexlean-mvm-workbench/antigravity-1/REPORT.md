# REPORT for `studio-lexlean-mvm-workbench` (`antigravity-1`)

Lab: antigravity. Item: [studio-lexlean-mvm-workbench](../../../../roadmap/items/studio-lexlean-mvm-workbench.md), #3939.

## What did not work

- Initial `cargo test --locked -p uor-r4-mvm` failed until `Cargo.lock` updated `uor-r4-mvm` dependency edges offline (`serde`, `serde_json`, `wasm-bindgen`, `js-sys`) using pinned workspace crate versions.
- Upstream `lexlean-r4` `288e2677` `compile_c_to_rv64_elf` dropped hardcoded `stdio.h` lookup outside the guest filesystem, requiring internal tests to invoke `compile_c_units_to_rv64_elf` with `/usr/include` headers from the booted guest.
- `remove_guest_file` initially checked only `/workspace/prism/*.lex.tex` and `/workspace/app/state`, allowing `/sbin/mvm-agent` deletion until system paths (`/bin`, `/sbin`, `/usr/bin`, `/usr/include`) were explicitly protected.
- Stripped `cargo`/`rustc` branches initially returned exit code `101` when `/workspace` had no `.rs` files; simplified `exec_cargo_or_rustc_command` to return exit code `127` (`unavailable`) unconditionally.
- `d23` ratchet initially tripped on a literal forbidden token inside `tests/internal/provenance.rs`; fixed without weakening provenance checks.

## What changed

- Upgraded [Cargo.toml](../../../../crates/uor-r4-mvm/Cargo.toml), [Cargo.lock](../../../../Cargo.lock), and [README.md](../../../../crates/uor-r4-mvm/README.md) (`rlib` + `cdylib`, feature `wasm` with target-gated `wasm-bindgen`/`js-sys`).
- Extracted 5 self-contained admission modules from `lexlean-r4` `288e2677` into [lexlean_admission.rs](../../../../crates/uor-r4-mvm/src/lexlean_admission.rs) and kept [spiralcore_vsock.rs](../../../../crates/uor-r4-mvm/src/spiralcore_vsock.rs) as a re-export.
- Ported [mvm.rs](../../../../crates/uor-r4-mvm/src/mvm.rs), [mvm_shell.rs](../../../../crates/uor-r4-mvm/src/mvm_shell.rs), [mvm_cc.rs](../../../../crates/uor-r4-mvm/src/mvm_cc.rs), and [vsock.rs](../../../../crates/uor-r4-mvm/src/vsock.rs), keeping `mvm_initramfs.rs` (`071e9c8d...`), `next_sector` CoW snapshot safety, `crate::elf::parse` header checks, exact vsock wire-length admission, `UORCOW01` CoW binary snapshot serialization, and honest exit-127 `cargo`/`rustc` refusals (zero AST-eval or model shortcut code).
- Added [sandbox.rs](../../../../crates/uor-r4-mvm/src/sandbox.rs) (`MvmSandbox`, `ExecResult`) and [wasm.rs](../../../../crates/uor-r4-mvm/src/wasm.rs) (`WasmMvmSandbox`), updated [lib.rs](../../../../crates/uor-r4-mvm/src/lib.rs), [mvm-uor.patch](../../../../crates/uor-r4-mvm/provenance/mvm-uor.patch), [provenance.rs](../../../../crates/uor-r4-mvm/tests/internal/provenance.rs), [mvm.rs](../../../../crates/uor-r4-mvm/tests/internal/mvm.rs), and [api.rs](../../../../crates/uor-r4-mvm/tests/api.rs).
- Extended [studio-lexlean-mvm-workbench.md](../../../../roadmap/items/studio-lexlean-mvm-workbench.md) `scope:` for the companion Foundry Web Studio + R4 + MVM PR.

## Measurements

- Native WASM module compiled cleanly to `/tmp/mvm-wasm-check/uor_r4_mvm_bg.wasm` (`1.2M`) + JS glue (`13K`).
- `cargo run --locked -q -p uor-r4-mvm --bin uor-mvm -- status`: `architecture=riscv64-rv64imac guest_cid=3`.
- `cargo run --locked -q -p uor-r4-mvm --bin uor-mvm -- collatz 27`: `limit=27 start=27 steps=111`.
- Provenance patch reversal recovers exact upstream `mvm.rs` (`331,436` bytes, SHA-256 `85aa69b4...`).

## Checks run at the head

- `cargo test --locked -p uor-r4-mvm`: 18 unit tests passed, 6 `api` integration tests passed (including all 512 Collatz inputs), 3 `cli` tests passed, 3 doc-tests passed.
- `cargo test --locked -p uor-r4-mvm --all-features` and `cargo test --doc --locked -p uor-r4-mvm`: all passed.
- `wasm-pack build crates/uor-r4-mvm --target web --no-opt --out-dir /tmp/mvm-wasm-check -- --locked --features wasm`: exited 0.
- `uor-harness ratchet d23` (`4451`), `d25` (`93`), `d32` (`31`), `cargo fmt --check -p uor-r4-mvm`, and `cargo run -q --locked -p uor-r4-claim-wording -- .`: all passed.

## Skills used

- `using-superpowers`, `test-driven-development`, `verification-before-completion`.

## Still open

- Browser Foundry shell integration, live OPFS CoW persistence, `uor-r4-integer` WASM wiring, Preact Web Studio archival, Playwright E2E, and `gh-pages` publishing remain for PR 2 (`antigravity/foundry-r4-studio`).

## Plain summary

`uor-r4-mvm` now carries the upgraded LexLean `288e2677` RV64IMAC MicroVM, POSIX/`jq`/heredoc shell, C99-to-ELF compiler, and `UORCOW01` snapshot persistence alongside `WasmMvmSandbox` (`wasm` feature), with all AST-eval and model shortcut code excluded and every native, WASM, provenance, ratchet, and claim-wording check passing.
