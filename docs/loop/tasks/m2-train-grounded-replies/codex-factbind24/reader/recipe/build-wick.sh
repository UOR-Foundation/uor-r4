#!/usr/bin/env bash
# Apply the adapter to a fresh archive of the pinned reader branch commit.
# Invoke from Wick; the archive may be produced on any clone holding the pin.
set -euo pipefail
recipe=$(dirname "$(realpath "$0")")
reader=$(dirname "$recipe")
archive=$(realpath "${1:?git archive of d4430f76074760ade107e082434cc4e2a55bbfef}")
destination=$(realpath -m "${2:?new rebuild root}")
[[ "$(git get-tar-commit-id < "$archive")" == d4430f76074760ade107e082434cc4e2a55bbfef ]]
mkdir -p "$destination/src" "$destination/bin"
tar -xf "$archive" -C "$destination/src"
cd "$destination/src"
patch -p1 < "$recipe/reader.patch"
"$HOME/.cargo/bin/rustup" run 1.97.1 cargo build --release --offline --locked \
    -p uor-r4-reader-runtime --bin native-fact-reader
cp target/release/native-fact-reader "$destination/bin/"
ln -s "$reader/state" "$destination/state"
sha256sum "$destination/bin/native-fact-reader"
