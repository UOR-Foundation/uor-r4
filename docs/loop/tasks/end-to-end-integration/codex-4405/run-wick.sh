#!/usr/bin/env bash
# [codex] Pinned physical capture and cold parity check for both native artifacts.
set -euo pipefail
umask 077
if [[ $# != 3 ]]; then echo 'usage: run-wick.sh RELEASE SHA NEW_CAPTURE' >&2; exit 2; fi
go=$1
out=$3
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
pin(){ jq -er --arg k "$1" '.pins[$k].sha256' "$go"; }
path(){ jq -er --arg k "$1" '.pins[$k].path' "$go"; }
test "$(sha "$go")" = "$2"
test "$(jq -er .schema "$go")" = uor-r4.4405-run/1
test "$(sha "$0")" = "$(pin dispatch)"
jq -r '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$go" | sha256sum --strict --quiet -c -
old=$(jq -er .base_root "$go")
(cd "$old/measure-v1"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c members.sha256)
mkdir "$out"
date -u +%FT%TZ > "$out/STARTED"
trap 'rc=$?; date -u +%FT%TZ > "$out/ENDED"; echo "$rc" > "$out/exit-code"' EXIT
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
devicego="$out/device-go.json"
jq -cn --arg gpu_uuid "$CUDA_VISIBLE_DEVICES" --arg driver_sha256 "$(pin driver)" --arg projection_sha256 "$(pin requests)" --arg stock_sha256 "$(pin stock)" --arg splice_sha256 "$(pin splice)" '$ARGS.named+{schema:"uor-r4.4405-eval/1"}' > "$devicego"
(
 exec 9<>/tmp/uor-r4-wick-gpu0.lock
 flock -n 9
 test -z "$(nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
 nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-gpu=uuid,name,driver_version --format=csv > "$out/device.csv"
 for arm in band0 band1; do
   args=("$devicego" "$(sha "$devicego")" "$(path requests)" "$arm" "$(path "$arm")" "$(path stock)" "$(path splice)")
   "$(path driver)" preflight "${args[@]}" > "$out/$arm-preflight.json"
   "$(path driver)" capture "${args[@]}" "$out/$arm.json"
 done
)
for arm in band0 band1; do
 "$(path replay)" "$(path "$arm")" "$(path requests)" "$out/$arm.json" "$(sha "$out/$arm.json")" > "$out/$arm-parity.json"
done
"$(path grade)" "$old" "$(path requests)" "$(path truth)" "$(pin truth)" "$out/band0.json" "$out/band1.json" > "$out/grade.json"
(cd "$out"; find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256; sha256sum --quiet --strict -c members.sha256; sha256sum members.sha256 > SEALED)
