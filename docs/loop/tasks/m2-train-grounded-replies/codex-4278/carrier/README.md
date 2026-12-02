# Protocol-2 bound instruction carrier

The optional ACT05 extension wraps the byte-identical ACT03 or ACT04 reader and adds native integer banks. An ordinary protocol-2 `--script` or `--say` opens the bound artifact with its codec. When the text has no eligible scope structure, the trace records `native_fallback` and the predecessor runs. A diagnostic `--instruction-state-file PATH` supplies fields to the second turn only. The sidecar binds the complete current prompt as SHA-256 of little-endian u32 IDs and uses half-open byte spans in the raw current user message. A hybrid diagnostic names its learned field in `learned_field` and omits its value. The carried trace records decoded byte spans and absolute token addresses.

On Wick, the release build uses the frozen source under `build/carrier-v4-source` and the same native flags as ordinary capture.

```sh
cargo build --manifest-path crates/uor-r4-integer/Cargo.toml \
  --offline --locked --release --features reader-serving --bin uor-chat
```

The source manifest, Rust toolchain, pinned client hash and build resource log are in `build/carrier-v4-*`. The checkout includes a one-line stack test import correction so the focused library tests run directly. The original compiler failure and the isolated verification are preserved in `build/carrier-tests.log`, `build/carrier-tests-baseline.patch` and `build/carrier-tests-isolated.log`.

```sh
cargo test --manifest-path crates/uor-r4-integer/Cargo.toml \
  --offline --locked --release --features reader-serving --lib role_action
cargo test --manifest-path crates/uor-r4-integer/Cargo.toml \
  --offline --locked --release --features reader-serving --lib discrete_d11::action_reader
```

`entry-wick.sh` compares one physically verified held TAKE across ordinary two-turn, first-turn and `--say` entries. It normalizes addresses by the start of each user tape and compares the reply IDs and original COPY references. `costs-wick.sh` pairs sealed native and assembled ordinary transcripts by the same input and history. Pass the optional development ID list to reproduce one complete quartet per fold. Wall and CPU time include model load, codec binding, turns and process output. Pure decode timing is unmeasured.

The prototypes allocate at artifact load. Turn inquiry allocates a decoded string, token boundaries, scope and action candidates, and distance scratch before writer steps. The writer reserves token and trace output storage before stepping. Its instruction carry, cursor, source checks and release use fixed-width values and perform no per-token allocation.
