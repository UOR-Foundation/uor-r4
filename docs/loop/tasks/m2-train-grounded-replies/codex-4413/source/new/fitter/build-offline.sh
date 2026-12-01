#!/usr/bin/env bash
set -euo pipefail
umask 077
stage=$(dirname "$(realpath "$0")")
cd "$stage"
a="$stage/aot"
export PKM_V4_STOCK_CUDA="$a/stock.cu" PKM_V4_STOCK_CUBIN="$a/stock.sm89.cubin" PKM_V4_STOCK_BACKEND="$a/stock-backend.rs"
export FACT_CREDIT_CUDA="$a/observer-v2.cu" FACT_CREDIT_CUBIN="$a/observer-v2.sm89.cubin" OMISSION_CUBIN="$a/omit-kv.sm89.cubin"
cargo build --offline --locked --release --manifest-path driver/Cargo.toml --target-dir target/device
cargo build --offline --locked --release --no-default-features --manifest-path driver/Cargo.toml --target-dir target/host
cargo test --offline --locked --release --manifest-path driver/Cargo.toml --target-dir target/device
cargo test --offline --locked --release --no-default-features --manifest-path driver/Cargo.toml --target-dir target/host
