#!/usr/bin/env bash
set -euo pipefail
umask 077
dir=$(cd "$(dirname "$0")" && pwd)
out=${1:?new output folder}
mkdir "$out"
out=$(cd "$out" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
parent="$runs/20261128-codex-release-oracle.hw5FNXmg"
cp "$parent/ordinary/build-v5/"{Cargo.toml,Cargo.lock} "$out/"
cp -R "$parent/uor-r4-tokenizer" "$out/"
mkdir "$out/src"
cp "$dir/main.rs" "$out/src/main.rs"
(cd "$out" && "$HOME/.cargo/bin/cargo" build --locked --offline --release)
"$out/target/release/source-boundary-audit" "$parent/inputs/tokenizer.json" \
    "$runs/20261127-codex-whole-turn-census/supply-inputs/squad-train-v2.0.json" \
    "$runs/20261128-codex-lexical-transfer/input/coqa-train-v1.0.json" "$out/supply.json"
