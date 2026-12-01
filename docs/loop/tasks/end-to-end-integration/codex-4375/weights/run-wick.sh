#!/usr/bin/env bash
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
w=${1:?successful fit and capture root}
d=/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4372-client.HxSuUI0t/target/release/deps
out=${2:?fresh readback directory}
mkdir "$out"
cd "$out"
"$HOME/.cargo/bin/rustc" --edition=2021 -C opt-level=3 -L "dependency=$d" \
    --extern "uor_r4_native_vector=$d/libuor_r4_native_vector-94ae2ca7b824ac8b.rlib" \
    --extern "serde_json=$d/libserde_json-6bd635c5b0e61624.rlib" \
    --extern "hex=$d/libhex-1676b31ebfafc0eb.rlib" \
    --extern "serde=$d/libserde-8fcd8d5076ce198f.rlib" \
    --extern "sha2=$d/libsha2-3c065f2583c984b2.rlib" "$src/main.rs" -o inventory
old=/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-matched-human-weights/zero/progress/0089/train/steps/0089/model.uorbfy03
args=("$old" 16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add)
for arm in aligned exchanged; do
     args+=("$w/fit/$arm/endpoint/model.uorbfy03" "$(jq -er '.model_sha256' "$w/fit/$arm/endpoint/receipt.json")")
done
./inventory "${args[@]}" > delta.json
sha256sum inventory delta.json > members.sha256
