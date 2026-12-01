#!/usr/bin/env bash
set -euo pipefail
umask 077
if [[ $# != 4 ]]; then
    echo 'Expected GO.json GO_SHA FIT.json FIT_SHA' >&2
    exit 2
fi
go=$(realpath -e -- "$1")
fit=$(realpath -e -- "$3")
verify_pin() {
    [[ $2 =~ ^[0-9a-f]{64}$ ]] && [[ $(sha256sum -- "$1" | cut -d' ' -f1) == "$2" ]]
}
verify_pin "$go" "$2"
verify_pin "$fit" "$4"

runs=/mnt/plexpool/uor-r4-corpus/runs
stage_manifest=$(jq -er '.stage_members.path' "$go")
stage=$(dirname -- "$stage_manifest")
[[ $(realpath -e -- "$stage_manifest") == "$stage_manifest" ]]
[[ $(dirname -- "$stage") == "$runs" && $(basename -- "$stage_manifest") == members.sha256 ]]
verify_pin "$stage_manifest" "$(jq -er '.stage_members.sha256' "$go")"
(cd "$stage" && sha256sum --strict --status -c members.sha256 && sha256sum --strict --status -c source-closure.sha256)
runner="$stage/target/release/uor-lexical-fit"
[[ -x "$runner" ]]
expected_uuid=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41
[[ $(nvidia-smi -i 0 --query-gpu=uuid --format=csv,noheader) == "$expected_uuid" ]]
[[ $(jq -er '.gpu_uuid_hex' "$go") == 7c813ad02151bb1d5efba3340b9a6a41 ]]
[[ -z ${LD_PRELOAD+x} && -z ${LD_LIBRARY_PATH+x} ]]

exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9 || { echo 'Wick GPU lease is occupied' >&2; exit 75; }
processes=$(nvidia-smi -i 0 --query-compute-apps=pid --format=csv,noheader,nounits)
[[ -z "$processes" ]] || { echo 'Wick GPU has a compute process' >&2; exit 75; }
receipt=$(mktemp -d "$runs/codex-4414-launch.XXXXXXXX")
printf 'Launch receipt %s\n' "$receipt"
sha256sum -- "$0" "$go" "$fit" "$stage_manifest" "$runner" > "$receipt/inputs.sha256"
nvidia-smi -i 0 --query-gpu=uuid,name,driver_version,memory.used --format=csv > "$receipt/device-before.csv"
date -u +'%FT%TZ' > "$receipt/started.utc"
if /usr/bin/time -p -o "$receipt/time.txt" \
    "$runner" released-train "$go" "$2" "$fit" "$4" \
    > "$receipt/stdout.txt" 2> "$receipt/stderr.txt"; then
    status=0
else
    status=$?
fi
printf '%s\n' "$status" > "$receipt/exit-code"
date -u +'%FT%TZ' > "$receipt/finished.utc"
nvidia-smi -i 0 --query-gpu=uuid,name,driver_version,memory.used --format=csv > "$receipt/device-after.csv"
if [[ $status == 0 ]]; then
    output=$(jq -er '.out' "$go")
    (cd "$output" && sha256sum --strict -c members.sha256) > "$receipt/output-checks.txt" || status=$?
fi
(cd "$receipt" && sha256sum ./* > members.sha256)
exit "$status"
