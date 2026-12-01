#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 5 ]] || { echo 'usage: transfer-wick.sh TRANSFER_GO SHA PRIMARY_GO PRIMARY_CAPTURE NEW_OUTPUT' >&2; exit 2; }
tg=$1
go=$3
run=$4
out=$5
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
tp(){ jq -er --arg k "$1" '.pins[$k].path' "$tg"; }
path(){ jq -er --arg k "$1" '.pins[$k].path' "$go"; }
test "$(sha "$tg")" = "$2"
test "$(sha "$0")" = "$(jq -er .pins.dispatch.sha256 "$tg")"
test "$(sha "$go")" = "$(jq -er .primary_go_sha256 "$tg")"
test "$(sha "$run/members.sha256")" = "$(jq -er .primary_members_sha256 "$tg")"
test "$(cat "$run/exit-code")" = 0
(cd "$run"; sha256sum --quiet --strict -c SEALED; sha256sum --quiet --strict -c members.sha256)
for release in "$tg" "$go"; do jq -r '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$release" | sha256sum --strict --quiet -c -; done
mkdir "$out"
date -u +%FT%TZ > "$out/STARTED"
trap 'rc=$?; date -u +%FT%TZ > "$out/ENDED"; echo "$rc" > "$out/exit-code"' EXIT
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
requests=$(tp requests)
(
 exec 9<>/tmp/uor-r4-wick-gpu0.lock
 flock -n 9
 test -z "$(nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
 for arm in frozen aligned swapped; do
    d=$out/$arm; mkdir "$d"
    model=$(path parent)
    if [[ $arm != frozen ]]; then model="$run/$arm/fit/checkpoint.bin"; fi
    test "$(sha "$model")" = "$(jq -er .checkpoint_sha256 "$run/$arm/parity.json")"
    jq --arg m "$(sha "$model")" --arg r "$(sha "$requests")" '.checkpoint_sha256=$m|.requests_sha256=$r' "$(path feature_go)" > "$d/feature-go.json"
    args=("$d/feature-go.json" "$(sha "$d/feature-go.json")" "$requests" "$model" "$(path stock)" "$(path feature_cubin)")
    "$(path feature_driver)" preflight "${args[@]}" > "$d/preflight.json"
    "$(path feature_driver)" capture "${args[@]}" "$d/features.jsonl"
 done
)
for arm in frozen aligned swapped; do
  d=$out/$arm; model=$(path parent)
  if [[ $arm != frozen ]]; then model="$run/$arm/fit/checkpoint.bin"; fi
  "$(path audit)" elections "$model" "$requests" "$d/features.jsonl" "$(tp aligned)" "$(tp swapped)" > "$d/teacher.json"
done
date -u +%FT%TZ > "$out/ENDED"
echo 0 > "$out/exit-code"
(cd "$out"; find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256; sha256sum --strict --quiet -c members.sha256; sha256sum members.sha256 > SEALED)
trap - EXIT
