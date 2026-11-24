#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
grades=$(realpath "${2:?registered grades}")
recount=$(realpath "${3:?independent grades}")
out=$(realpath -m "${4:?new agreement directory}")
mkdir "$out"
for arm in predecessor native authenticated wrong-address; do
  jq -ce --arg arm "$arm" --slurpfile score "$grades/rows.json" -f "$r/analysis/agreement.jq" \
    "$recount/$arm.path.json" > "$out/$arm.agrees.json"
done
