# [codex] Rebuild the shared protocol-2 client

[codex] Run [restore.sh](restore.sh) from this repository. It exports the prior Git sources into a new temporary directory, applies the registered narrow D11 facade and the [frequency client patch](frequency-client.patch), and checks all 437 pinned source files. The two small base-workspace files reproduce the isolated dependency graph. On Wick the source restore built the exact common client. On macOS the independent source restore verified all 437 checksums. [Compiler and executable identity](binary-identity.txt)

[codex] In the restored directory, build with the pinned Wick Rust toolchain and Cargo cache:

```sh
RUSTFLAGS="--remap-path-prefix=$PWD=/uor-r4-4415-src" cargo build --target-dir remapped-target --locked --offline --no-default-features -p uor-r4-integer --features p4-frequency-client --release --bin uor-chat
```

[codex] The normal `uor-chat --messages` path accepts either the signed lexical attachment or a 584-byte count attachment. For the latter, supply `--p4-frequency FILE` and `--p4-frequency-mode additive-q32` or `count-first`. Each requires the bound P4 state and valid checksum. Native sessions consume only the current causal history and common prior. Physical checks with real prompts are a separate stage.
