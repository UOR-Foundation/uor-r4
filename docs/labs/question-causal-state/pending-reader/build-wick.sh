#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned pending intervention writer}")
cd "$writer"
test ! -e CANDIDATE.sha256
export PATH="$HOME/.cargo/bin:$PATH"
{
    rustc -Vv
    cargo -V
    uname -sm
} > toolchain.txt
{
    (cd source && CARGO_TARGET_DIR="$writer/target" cargo build \
        --manifest-path docs/labs/question-causal-state/direct-retry/Cargo.toml \
        --offline --locked --release)
    sha256sum target/release/direct-retry-writer
} > exact-source-build.log 2>&1
(cd source && CARGO_TARGET_DIR="$writer/target" cargo test \
    --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml \
    --offline --locked --release --lib) > runtime-tests.log 2>&1
