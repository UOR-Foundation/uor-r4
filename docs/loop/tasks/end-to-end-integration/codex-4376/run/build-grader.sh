#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
out=${1:?new build directory}
d=/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4372-client.HxSuUI0t/target/release/deps
mkdir "$out"
cd "$out"
n="$d/libuor_r4_native_vector-94ae2ca7b824ac8b.rlib"; j="$d/libserde_json-6bd635c5b0e61624.rlib"
s="$d/libsha2-3c065f2583c984b2.rlib"; h="$d/libhex-1676b31ebfafc0eb.rlib"; t="$d/libuor_r4_tokenizer-845241a9374c2c0b.rlib"
sha256sum "$here/grade.rs" "$n" "$j" "$s" "$h" "$t" > source.sha256
"$HOME/.cargo/bin/rustc" --edition=2021 -C opt-level=3 -L "dependency=$d" \
    --extern "uor_r4_native_vector=$n" --extern "serde_json=$j" --extern "sha2=$s" --extern "hex=$h" \
    --extern "uor_r4_tokenizer=$t" "$here/grade.rs" -o grader
sha256sum grader > binary.sha256
