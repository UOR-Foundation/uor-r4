#!/usr/bin/env bash
set -euo pipefail
umask 077
unit="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$unit"
sha256sum -c stock.sha256
sha256sum -c driver-upstream.sha256
export PKM_V4_STOCK_CUDA="$unit/stock.cu"
export PKM_V4_STOCK_CUBIN="$unit/stock.sm89.cubin"
export PKM_V4_STOCK_BACKEND="$unit/stock-backend.rs"
export FACT_CREDIT_CUDA="$unit/observer-v2.cu"
export FACT_CREDIT_CUBIN="$unit/observer-v2.sm89.cubin"
export OMISSION_CUBIN="$unit/omit-kv.sm89.cubin"
cargo build --offline --locked --release --manifest-path "$unit/driver/Cargo.toml"
