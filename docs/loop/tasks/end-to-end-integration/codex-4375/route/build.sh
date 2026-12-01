#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd -- "$(dirname -- "$0")" && pwd)
out=${1:?fresh result directory}
[[ "$(hostname -s)" == wick ]]
deps=/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4372-client.HxSuUI0t/target/release/deps
mkdir -- "$out"
cd -- "$out"
native="$deps/libuor_r4_native_vector-94ae2ca7b824ac8b.rlib"
json="$deps/libserde_json-6bd635c5b0e61624.rlib"
sha="$deps/libsha2-3c065f2583c984b2.rlib"
hex="$deps/libhex-1676b31ebfafc0eb.rlib"
rustc=${RUSTC:-$HOME/.cargo/bin/rustc}
"$rustc" -Vv > rustc.txt
sha256sum "$here/main.rs" "$native" "$json" "$sha" "$hex" > inputs.sha256
printf '%s  %s\n' \
    aa712cc7050beac95f48d5694e4d6ab508adb5159f9e5f05f71ed1cd79860d28 "$native" \
    3f8476c090a90035cf7b8c28dd39bb30451b099dd47671b34d7174b25cee9ab7 "$json" \
    0b6f664c987d46b69b950f552153c28b2cefcdc5da3761e0c3bad4e4c042a074 "$sha" \
    3e0c9a8f8f8d8910f3a87c06a41a79ac9ed5da4233116be62261aaedfb7b316f "$hex" |
    sha256sum --strict -c - > pin-check.txt
"$rustc" --edition=2021 -C opt-level=3 -L "dependency=$deps" \
    --extern "uor_r4_native_vector=$native" --extern "serde_json=$json" \
    --extern "sha2=$sha" --extern "hex=$hex" \
    "$here/main.rs" -o release-route-parity
sha256sum release-route-parity > executable.sha256
