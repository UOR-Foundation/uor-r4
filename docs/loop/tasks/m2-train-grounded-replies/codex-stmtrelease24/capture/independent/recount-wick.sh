#!/usr/bin/env bash
set -euo pipefail
base=$(cd "$(dirname "$0")" && pwd)
r=$(realpath "${1:?run root}")
lane="${2:?statement or release}"
raw=$(realpath "${3:?raw results}")
common=$(realpath "${4:?graded results}")
out="${5:?new result directory}"
umask 077
mkdir "$out"
(cd "$raw" && sha256sum --strict --quiet -c raw.sha256)
(cd "$common" && sha256sum --strict --quiet -c graded.sha256)
for graded in "$common"/*.rows.json; do
    arm=$(basename "$graded" .rows.json)
    jq -ce --slurpfile raw "$raw/$arm.json" -f "$base/recount.jq" \
        "$r/capture/$lane/reference.json" > "$out/$arm.rows.json"
    jq -ce --slurpfile common "$graded" -f "$base/compare-common.jq" \
        "$out/$arm.rows.json" > "$out/$arm.summary-agreement.json"
    if [[ $lane == statement ]]; then
        jq -ce --slurpfile refs "$r/capture/$lane/reference.json" -f "$base/recount-controls.jq" \
            "$out/$arm.rows.json" > "$out/$arm.controls.json"
    fi
done
(cd "$out" && sha256sum -- *.json > recount.sha256 && sha256sum --strict --quiet -c recount.sha256)
