#!/usr/bin/env bash
set -euo pipefail
umask 077
export LC_ALL=C
stage=$(dirname "$(realpath "$0")")
[[ $(hostname -s) == wick ]]
[[ $# == 5 ]] || { echo 'usage: dispatch.sh REVIEWED_GO GO_SHA INDEPENDENT_FIT FIT_SHA REVIEWED_MEMBERS_SHA' >&2; exit 2; }
manifest="$stage/members.sha256"
[[ "$5" =~ ^[0-9a-f]{64}$ ]]
manifest_line=$(sha256sum -- "$manifest")
[[ "${manifest_line%% *}" == "$5" ]]
(cd "$stage" && sha256sum --strict --quiet -c "$manifest")
source "$stage/launch-checks.sh"
go=$(realpath "$1")
go_sha=$2
fit=$(realpath "$3")
fit_sha=$4
binary="$stage/target/device/release/v4-real-kv-fitter"
host="$stage/target/host/release/v4-real-kv-fitter"
verify_host "$stage" "$5" "$go" "$go_sha" "$fit" "$fit_sha" "$host"
"$host" check-release "$go" "$go_sha" "$fit" "$fit_sha" "$binary" "$stage/dispatch.sh"
out=$(jq -er '.out' "$go")
gpu=$(jq -er '.device' "$go")
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
export CUDA_VISIBLE_DEVICES="$gpu" CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
device=$(nvidia-smi -i "$gpu" --query-gpu=uuid,name,compute_cap --format=csv,noheader,nounits)
[[ "$device" == "$gpu, NVIDIA GeForce RTX 4090, 8.9" ]]
idle_compute_pids "$gpu"
mkdir "$out"
trap 'rc=$?; printf "%s\n" "$rc" > "$out/exit-code"' EXIT
cp "$go" "$out/authorization.go.json"
cp "$fit" "$out/authorization.fit.json"
for arm in stock-unmasked zero-redirection omit-asked omit-rival; do
    /usr/bin/time -f '%e %M' -o "$out/$arm.time" "$binary" fit "$go" "$go_sha" "$fit" "$fit_sha" "$stage/dispatch.sh" "$arm"
done
sha(){ sha256sum "$1" | cut -d' ' -f1; }
"$host" compare "$(dirname "$(jq -er '.packet_members.path' "$go")")" "$(jq -er '.candidates.path' "$go")" "$(jq -er '.tokenizer.path' "$go")" \
    "$go_sha" "$fit_sha" "$(jq -er '.binary.sha256' "$go")" \
    "$out/stock-unmasked" "$(sha "$out/stock-unmasked/summary.json")" \
    "$out/zero-redirection" "$(sha "$out/zero-redirection/summary.json")" \
    "$out/omit-asked" "$(sha "$out/omit-asked/summary.json")" \
    "$out/omit-rival" "$(sha "$out/omit-rival/summary.json")" > "$out/cross-arm.json"
