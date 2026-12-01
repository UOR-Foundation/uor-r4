#!/usr/bin/env bash
# [codex] Run after signed FIT and preflight, under the shared Wick lock.
set -euo pipefail
umask 077
prior=$1
output=$2
pin=$3
device=$4
go=$5
observer=$6
stock=$7
test ! -e "$output"
mkdir "$output"
cd "$output"
printf '%s  %s\n' "$pin" "$go" | sha256sum --strict --check -
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_JIT CUDA_FORCE_PTX_JIT
exec 9>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
active=$(nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)
test -z "$active"
for arm in frozen true exchanged; do
    "$device" capture "$go" "$pin" "$prior/panel/client/projection.jsonl" "$arm" \
        "$prior/fit/$arm/model.uorbfy04" "$stock" "$observer" "$output/$arm.json"
done
sha256sum frozen.json true.json exchanged.json > members.sha256
sha256sum --strict --quiet -c members.sha256
