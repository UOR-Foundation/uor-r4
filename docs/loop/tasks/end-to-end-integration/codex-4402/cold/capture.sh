#!/usr/bin/env bash
# [codex] Run on Wick after the independent FIT and top-session release.
set -euo pipefail
umask 077
if [[ $# != 7 ]]; then
    echo 'usage: capture.sh DRIVER DRIVER_SHA COLD_GO COLD_SHA TEACHER_GO TEACHER_SHA NEW_OUTPUT' >&2
    exit 2
fi
driver=$1
driver_sha=$2
cold_go=$3
cold_sha=$4
teacher_go=$5
teacher_sha=$6
output=$7
printf '%s  %s\n' "$driver_sha" "$driver" "$cold_sha" "$cold_go" "$teacher_sha" "$teacher_go" |
    sha256sum --strict --check -
mkdir "$output"
"$driver" preflight "$cold_go" "$cold_sha" > "$output/cold-preflight.json"

export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41
export CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
exec 9>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
active=$(nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)
test -z "$active"
"$driver" ordinary "$cold_go" "$cold_sha" "$output/ordinary"
"$driver" physical "$cold_go" "$cold_sha" "$output/physical" "$output/ordinary"
"$driver" teacher-preflight "$cold_go" "$cold_sha" "$teacher_go" "$teacher_sha" > "$output/teacher-preflight.json"
"$driver" teacher "$cold_go" "$cold_sha" "$teacher_go" "$teacher_sha" "$output/teacher" "$output/physical"

cd "$output"
find ordinary physical teacher -type f -print0 |
    LC_ALL=C sort -z |
    xargs -0 sha256sum > members.sha256
sha256sum cold-preflight.json teacher-preflight.json >> members.sha256
sha256sum --strict --quiet --check members.sha256
sha256sum members.sha256 | cut -d' ' -f1 > SEALED
