#!/usr/bin/env bash
set -euo pipefail
umask 077
export LC_ALL=C
stage=$(dirname "$(realpath "$0")")
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
[[ $# == 5 && $(hostname -s) == wick ]] || { echo 'usage: dispatch.sh GO GO_SHA FIT FIT_SHA REVIEWED_MEMBERS_SHA' >&2; exit 2; }
go=$(realpath "$1")
fit=$(realpath "$3")
[[ $5 =~ ^[0-9a-f]{64}$ && $(sha "$stage/members.sha256") == "$5" ]]
(cd "$stage" && sha256sum --strict --quiet -c members.sha256)
host="$stage/target-host/release/kv-sequential-driver"
bin="$stage/target-device/release/kv-sequential-driver"
args=("$go" "$2" "$fit" "$4" "$bin" "$5")
preflight=$("$host" preflight "${args[@]}")
out=$(jq -er .out <<<"$preflight")
gpu=$(jq -er .gpu_uuid <<<"$preflight")
mkdir "$out"
finish(){
    local code=$?
    trap - EXIT
    printf '%s\n' "$code" >"$out/exit-code"
    (cd "$out" && find . -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum >members.sha256 &&
        sha256sum --strict --quiet -c members.sha256) || exit 70
    exit "$code"
}
trap finish EXIT
printf '%s\n' "$preflight" >"$out/preflight.json"
cp "$go" "$out/authorization.go.json"
cp "$fit" "$out/authorization.fit.json"
[[ $(sha "$out/authorization.go.json") == "$2" && $(sha "$out/authorization.fit.json") == "$4" ]]
printf '%s\n' "$5" >"$out/stage-members.sha256"
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
export CUDA_VISIBLE_DEVICES="$gpu" CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
dev=$(nvidia-smi -i "$gpu" --query-gpu=uuid,name,compute_cap --format=csv,noheader,nounits)
[[ "$dev" == "$gpu, NVIDIA GeForce RTX 4090, 8.9" ]]
apps=$(nvidia-smi -i "$gpu" --query-compute-apps=pid --format=csv,noheader,nounits)
[[ -z "$apps" ]]
printf '%s\n' "$dev" >"$out/device.txt"
nvidia-smi -i "$gpu" --query-gpu=timestamp,power.draw,memory.used --format=csv >"$out/before-device.csv"
/usr/bin/time -f 'elapsed_seconds=%e\npeak_host_rss_kib=%M\nchild_exit=%x' -o "$out/cost.txt" \
    "$bin" device "${args[@]}" >"$out/result.json" 2>"$out/stderr.txt"
nvidia-smi -i "$gpu" --query-gpu=timestamp,power.draw,memory.used --format=csv >"$out/after-device.csv"
jq -e '.schema=="uor-r4.kv-sequential-finite-result/1" and .finite.semantic_words_match
      and .finite.reachable_stock_nonzero_continuation and (.finite.corruption_refusals|length==4)' "$out/result.json" >/dev/null
