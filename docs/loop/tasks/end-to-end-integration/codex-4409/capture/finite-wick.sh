#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 7 ]] || { echo 'usage: finite-wick.sh DRIVER STOCK_CUBIN OBSERVER_CUBIN AUDIT PARENT FITTER_FINITE NEW_ROOT' >&2; exit 2; }
driver=$1
stock=$2
observer=$3
audit=$4
parent=$5
fit=$6
out=$7
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }

parent_pin=0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b
stock_pin=35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47
[[ $(sha "$parent") == "$parent_pin" && $(sha "$stock") == "$stock_pin" ]]
cd "$(dirname "$(realpath "$0")")"
mkdir "$out"
bash scan.sh "$stock" stock "$out/stock-scan"
bash scan.sh "$observer" observer "$out/observer-scan"
printf '%s\n' '{"id":0,"prefix":[0,18,42]}' > "$out/synthetic.jsonl"
if [[ $fit != NA ]]; then
    [[ $(sha "$fit/checkpoint.bin") == "$(jq -er .checkpoint_sha256 "$fit/summary.json")" ]]
    jq -es '
        length == 15 and
        ([.[].id] == [range(15)]) and
        (.[0] == {"id":0,"prefix":[0,19,319]}) and
        (all(.[]; (.prefix | length) <= 16))
    ' "$fit/prefixes.jsonl" >/dev/null
fi

export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
test -z "$(nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-gpu=uuid,name,driver_version --format=csv > "$out/device.csv"
date -u +%FT%TZ > "$out/STARTED"

capture() {
    local name=$1 checkpoint=$2 requests=$3
    local checkpoint_pin requests_pin
    checkpoint_pin=$(sha "$checkpoint")
    requests_pin=$(sha "$requests")
    jq -n \
        --arg device "$CUDA_VISIBLE_DEVICES" --arg driver "$(sha "$driver")" \
        --arg requests "$requests_pin" --arg checkpoint "$checkpoint_pin" \
        --arg stock "$stock_pin" --arg observer "$(sha "$observer")" '
        {
            schema: "uor-r4.4409-tail-pkm-capture/1",
            source: "814b5012eee76def3496ff8a497fef5aa4d53c0e",
            gpu_uuid: $device,
            driver_sha256: $driver,
            requests_sha256: $requests,
            checkpoint_sha256: $checkpoint,
            stock_sha256: $stock,
            observer_sha256: $observer
        }
    ' > "$out/$name-go.json"
    local go="$out/$name-go.json"
    local output="$out/$name.jsonl"
    local args=("$go" "$(sha "$go")" "$requests" "$checkpoint" "$stock" "$observer")
    "$driver" preflight "${args[@]}" > "$out/$name-preflight.txt"
    "$driver" capture "${args[@]}" "$output"
    "$driver" parity "$checkpoint" "$checkpoint_pin" "$requests" "$requests_pin" \
        "$output" "$(sha "$output")" > "$out/$name-parity.json"
}

capture frozen "$parent" "$out/synthetic.jsonl"
"$audit" plant "$parent" "$out/frozen.jsonl" "$(sha "$out/frozen.jsonl")" "$out/planted" > "$out/planted.json"
capture selected "$out/planted/selected.bin" "$out/synthetic.jsonl"
capture unselected "$out/planted/unselected.bin" "$out/synthetic.jsonl"
"$driver" reencode "$out/planted/selected.bin" "$(sha "$out/planted/selected.bin")" "$out/planted/reopened.bin"
cmp "$out/planted/selected.bin" "$out/planted/reopened.bin"
capture reopened "$out/planted/reopened.bin" "$out/synthetic.jsonl"
"$driver" controls "$out/frozen.jsonl" "$(sha "$out/frozen.jsonl")" \
    "$out/selected.jsonl" "$(sha "$out/selected.jsonl")" \
    "$out/reopened.jsonl" "$(sha "$out/reopened.jsonl")" \
    "$out/unselected.jsonl" "$(sha "$out/unselected.jsonl")" > "$out/controls.json"

if [[ $fit != NA ]]; then
    capture fitter-parent "$parent" "$fit/prefixes.jsonl"
    capture fitter-reopened "$fit/checkpoint.bin" "$fit/prefixes.jsonl"
fi

date -u +%FT%TZ > "$out/ENDED"
flock -u 9
find "$out" -type f ! -name MEMBERS.sha256.unsealed -print0 | sort -z | xargs -0 sha256sum > "$out/MEMBERS.sha256.unsealed"
mv "$out/MEMBERS.sha256.unsealed" "$out/MEMBERS.sha256"
