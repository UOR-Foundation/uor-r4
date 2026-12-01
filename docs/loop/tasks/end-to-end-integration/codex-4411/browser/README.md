# [codex] Ordinary Rust client in Chrome

[codex] Headless Chrome 157 on Wick executed the band-aware ordinary Rust client compiled to WebAssembly. The test used the one-update finite joint checkpoint and the two synthetic role histories from the registered finite controls. Each history ran cold at caps one and six. Chrome and the native client returned the same output bytes, complete original token IDs, prompt hash, carry and shift digests, and stop on all four invocations. At cap six one reply was ` 1873` followed by EOS and the other was ` first` followed by EOS. Both clients refused an incorrect trusted manifest hash before writing a trace. These synthetic prompts establish execution across two runtimes. The trained 4411 checkpoints, Mac browser speed, Studio integration, and conversation quality each require separate evidence. [Receipt](../evidence/finite-browser.json)

[codex] The executable came from the same isolated current-main workspace with the single band-aware rotor source that produced the native compatibility receipt. Chrome ran with GPU acceleration disabled. A private loopback server provided the WebAssembly module, model bytes, tokenizer, ordinary manifest, and the two synthetic messages. The browser instantiated the module and executed every transition using an in-memory filesystem. Node compared the output against a separate invocation of the native Rust executable. The WebAssembly client was 547,770 bytes and the model was 21,734,468 bytes. [Client source identity](../CLIENT-COMPATIBILITY.md)

[codex] The first harness used a line-buffered console and lost a single space that the ordinary CLI emitted without a newline. The final harness compares raw stdout bytes. A second harness assertion incorrectly expected another recurrent update after EOS. The final check counts the prompt boundary and one boundary for each emitted token that the client feeds back. It still compares the complete browser trace to native independently. Earlier captures remain in the Wick run.

## Reproduction

[codex] Work in the private Wick stage `/mnt/plexpool/uor-r4-corpus/runs/codex-4411-recurrent.zh5StPOb`. The build source is its `current-main-cli.fgEU86UL` workspace. The browser stage is `finite-wasm.AIUxuaH7`. Rust 1.97.1, Node 22 and the existing Chrome installation were used. The browser test uses only the JavaScript modules from `@bjorn3/browser_wasi_shim@0.4.2`. The npm tarball SHA-256 is `9c0281520d0e99f027ec7c1c79b4036c0f8168ed9bf98aba19db4737a1333782`. Its installation runs no scripts. Build the client in the isolated workspace and use the two scripts in this directory for the comparison.

```sh
stage=/mnt/plexpool/uor-r4-corpus/runs/codex-4411-recurrent.zh5StPOb
source_dir=$stage/current-main-cli.fgEU86UL
browser_stage=$stage/finite-wasm.AIUxuaH7
finite=$stage/client-finite.PK13iSas/ordinary
tokenizer=$(jq -er '.pins.tokenizer.path' "$stage/release-v2/GO.json")
cargo build --manifest-path "$source_dir/Cargo.toml" --locked --offline --release \
  --target wasm32-wasip1 --target-dir "$browser_stage/target" -p uor-r4-integer \
  --no-default-features --features butterfly-v4-client --bin uor-chat
node run.mjs "$browser_stage/target/wasm32-wasip1/release/uor-chat.wasm" \
  "$browser_stage/package/dist" /usr/bin/google-chrome "$source_dir/target/release/uor-chat" \
  "$stage/finite-v1/joint/checkpoint.bin" "$tokenizer" "$finite/manifest.json" "$finite" NEW_OUTPUT_DIR
```

[codex] Wick's retained browser build, exact shim modules, raw browser output and native traces are listed in `finite-replay-seal/members.sha256`, SHA-256 `3cb9f3637323322387b63f8352085b339ac4e1c84721a5d0750169f4552700e7`, relative to the browser stage. From the browser stage run `sha256sum --strict -c finite-replay-seal/SEALED` followed by `sha256sum --strict -c finite-replay-seal/members.sha256`.

[codex] A second cold browser test used the actual frozen 4411 parent checkpoint, SHA-256 `0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b`. Its manifest and weights came from the TRAIN release. Only the two synthetic role histories were used. Four ordinary invocations again matched the native executable, including the two self-fed EOS replies. The frozen parent and the one-update fixture happened to return the same text on these histories. Each artifact's state traces were compared with its own native reference. The final harness also repeated the original one-update fixture receipt byte for byte. The additional run and sealed raw traces are stored in `browser-reopen.b8Ie45us` under the same Wick stage. [Frozen checkpoint in Chrome](../evidence/frozen-browser.json)

[codex] The first completed 768-update write-only checkpoint was also reopened cold on the same two synthetic orchard questions. The browser and native clients both returned ` 1873` followed by EOS for the question about the entrance and the question about the window. The source said the entrance was violet and the window was gold. This gives a concrete example where browser parity succeeded and factual answering failed. [Completed write-only checkpoint in Chrome](../evidence/write-browser.json)

## [codex] WebAssembly memory for the 768-update model

[codex] Two fresh headless Chrome processes on Wick's Ryzen 9 9950X each replayed the same four positive synthetic calls. Every fresh WASM instance started at 1,114,112 bytes of addressable linear memory and finished at **85,131,264 bytes (81.1875 MiB)**. The wrong-manifest call stayed at its initial extent. This is a direct reading of `WebAssembly.Memory.buffer.byteLength`; the JS filesystem, Chrome process, compiled module and other tab allocations are outside it. The artifact is 21,734,468 bytes and the WASM client is 547,770 bytes. [Two-run footprint receipt](../evidence/write-browser-footprint.json)

[codex] Across the eight positive calls, the ordinary Rust entry point took **133–157 ms** rounded to milliseconds, including in-memory artifact checks, preparation, prompt processing, one to six output IDs, and trace generation. The clock starts after asset fetching and module instantiation. Chrome ran without GPU acceleration on the shared Wick host during training. These short cold instances do not measure steady-state decoding, laptop speed, full tab memory or model quality. Each run reproduced all four native output/trace comparisons and the incorrect-manifest refusal. Raw readbacks are sealed in `browser-footprint.N45Tlxe3` under the Wick stage.

## [codex] Does the published Studio runtime admit the native checkpoint?

[codex] On 29 November 2026 the public Studio model catalog exposed Qwen3-0.6B and Qwen3-1.7B, both in the UORR4V13 format. We fetched the published catalog and runtime and authenticated their Git blobs against Pages commit `59e5104bb679aabac643ada3c048678c7ebd2dec`. Clean Chrome on Wick ran these exact two files from localhost. The exported Studio model-loading function rejected the research model ID before opening any weights. A second clean profile added a UORBFY04 entry to a copy of the catalog. The unchanged Studio runtime filtered it out and rejected the load again. The result covers the deployed model-selection and loading API; it does not qualify a live UI interaction or measure chat quality. [Admission receipt](../evidence/studio-admission.json) · [Published catalog](https://r4-laboratories.github.io/uor-r4/studio/models.json)

[codex] The working 4411 browser trace above uses the native band-aware Rust executable compiled to WASI. The Studio selector dispatches V13 to a different worker. A native integration needs a selector and worker that pass the trusted manifest, tokenizer, unchanged checkpoint and role history into that same native transition. Test the first content ID, self-fed IDs, state boundaries, raw bytes and EOS against the ordinary Rust client before attributing a Studio reply to the native weights. D90 designates the external V13 models as temporary Studio models until native M4+. The native experiment does not change that product selection. [Decision D90](../../../../../integration/DECISIONS.md) · [Shipping runtime source](../../../../../../web/studio/foundry/studio/shell/uor-r4-runtime.mjs)

[codex] To reproduce, place the two pinned Pages files named `models.json` and `uor-r4-runtime.mjs` in a new private directory on Wick and run `node studio-admission.mjs ABSOLUTE_DIRECTORY`. The four test inputs and two mode results are preserved in `studio-admission.eHWMTsUj` under the private 4411 stage. The manifest of six files has SHA-256 `525dea03178cfa4d16462c0da3322568f43188069ecb73c25a737271c7b41384`.
