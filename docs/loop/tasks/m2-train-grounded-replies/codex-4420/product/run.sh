#!/usr/bin/env bash
set -euo pipefail
umask 077
task=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$task/../../../../../.." && pwd)
mkdir -p "$repo/local/codex"
stage=$(mktemp -d "$repo/local/codex/4420-product.XXXXXXXX")
printf '%s\n' "$stage"
ssh wick bash -s < "$task/collect.sh" 2> "$stage/authentication.log" | tar xf - -C "$stage"
export CARGO_TARGET_DIR="$stage/target"
cargo test --locked --manifest-path "$task/Cargo.toml" > "$stage/tests.log" 2>&1
cargo build --release --locked --manifest-path "$task/Cargo.toml" > "$stage/build.log" 2>&1
/usr/bin/time -p "$CARGO_TARGET_DIR/release/p4-legal-product" "$stage" > "$stage/prefixes.jsonl" 2> "$stage/arithmetic.time"
jq -s -f "$task/aggregate.jq" "$stage/prefixes.jsonl" > "$stage/aggregate.json"
cmp "$task/aggregate.json" "$stage/aggregate.json"
