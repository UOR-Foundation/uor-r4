#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?root}")
grade=$(realpath "${2:?registered scores}")
recount=$(realpath "${3:?physical recount}")
out=$(realpath -m "${4:?new agreement directory}")
mkdir "$out"
for arm in predecessor native stop home correct swapped; do
  jq -ce --arg arm "$arm" --slurpfile registered "$grade/rows.json" -f "$r/analysis/agreement.jq" \
    "$recount/$arm.json" > "$out/$arm.agrees.json"
done
