#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
build=${1:?fresh build directory}
src=/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-release-oracle.hw5FNXmg
mkdir "$build"
cp "$src/ordinary/build-v5/"{Cargo.toml,Cargo.lock} "$build/"
cp -R "$src/uor-r4-tokenizer" "$build/"
mkdir "$build/src"
cp "$here/grade.rs" "$build/src/main.rs"
(cd "$build" && "$HOME/.cargo/bin/cargo" build --offline --locked --release)
