#!/usr/bin/env bash
set -euo pipefail
unit=$(realpath "${1:?run directory}")
cd "$unit/build/source"
export PATH="$HOME/.cargo/bin:$PATH" CARGO_TARGET_DIR="$unit/build/target" CARGO_BUILD_JOBS=4
cargo build --locked --offline --release -p uor-r4-integer --features reader-serving,p1-count-serving --bin uor-chat > "$unit/build/client-build.log" 2>&1
cargo test --locked --offline --release -p uor-r4-tokenizer --lib > "$unit/build/tokenizer-test.log" 2>&1
cargo test --locked --offline --release -p uor-r4-reader-runtime > "$unit/build/runtime-test.log" 2>&1
cargo test --locked --offline --release -p uor-r4-integer --features reader-serving,p1-count-serving --bin uor-chat > "$unit/build/client-test.log" 2>&1
cargo test --locked --offline --release -p uor-r4-integer --features reader-serving,p1-count-serving --lib question_reader > "$unit/build/carrier-test.log" 2>&1
cargo check --locked --offline -p uor-r4-integer --no-default-features --features serving-wasm --bin uor-chat > "$unit/build/no-reader.log" 2>&1
sha256sum "$CARGO_TARGET_DIR/release/uor-chat" > "$unit/build/BINARY.sha256"
