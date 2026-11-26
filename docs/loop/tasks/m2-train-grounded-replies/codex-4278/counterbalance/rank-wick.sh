#!/usr/bin/env bash
# Read the frozen fold-8 artifact on the new 128 authentic conversations.
set -euo pipefail
test "$(hostname -s)" = wick
r=$(realpath "${1:?Wick study root}")
# Only the inherited codec path is used below. Set study-specific paths after sourcing.
source "$r/panel-input/predecessor-paths.sh"
panel=$(realpath "${2:?stock-bound complement panel}")
out=$(realpath -m "${3:?new readback directory}")
lease=$(realpath -m "${4:?new physical lease receipt}")
bases=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-admission-quartets/relation-models-v1/matched
tool="$r/build/fit-v1/target/release/bound-instruction-fit"
device="$r/build/fit-v1/bound-device-aot"
lock="$r/build/fit-v1/source/docs/loop/tasks/m2-train-grounded-replies/codex-4267/device-wick.sh"
words="$r/fit-physical-v1/primary.words"
test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
test "$(sha256sum "$words" | cut -d' ' -f1)" = af4dca2e0a5b75dd3401264165df13fdb4d9b82ddc18fc625b68804e997a4934
(cd "$panel" && sha256sum -c --strict --quiet SHA256SUMS)
ref="$panel/natural/reference.json"
jq -e 'length==128 and (map(.id)|unique|length)==128 and
   (map(.complement_of)|unique|length)==128 and all(.[]; (.stock.earlier|length)>0 and .fold==8)' "$ref" >/dev/null
mkdir "$out"
"$tool" replay "$bases/fold-8/ordered-all.d11" "$codec" "$r/fit-physical-v1/models" "$ref" "$out/natural"
bash "$lock" "$lease" env CUDA_DISABLE_PTX_JIT=1 CUDA_FORCE_PTX_JIT=0 \
    "$device" rank "$words" "$out/natural/queries.bin" "$out/natural/device.words"
cmp "$out/natural/rust.words" "$out/natural/device.words"
test "$(stat -c %s "$out/natural/device.words")" -eq $((128*4*29*4))
(cd "$out/natural" && sha256sum queries.bin *.words rust.json rust.jsonl > READBACK.sha256)
sha256sum "$panel/SHA256SUMS" "$words" "$tool" "$device" "$ref" "$codec" "$lease/SHA256SUMS" > "$out/inputs.sha256"
(cd "$out" && sha256sum natural/READBACK.sha256 inputs.sha256 > SHA256SUMS)
