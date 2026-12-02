#!/usr/bin/env bash
set -euo pipefail
cd "${1:?calibration root}"
sha256sum --strict --quiet -c capture.sha256
codec=$(awk 'NR==4 {print $2}' recipe/inputs.sha256)
mkdir observed-grades
for label in conditional-opener conditional-both revised-opener revised-both; do
  jq -c --arg label "$label" 'select(.label==$label) | {id,record,exit:0}' raw/rows.jsonl > "observed-grades/$label.jsonl"
  jq -en --argjson test false --slurpfile raw "observed-grades/$label.jsonl" \
    --slurpfile reference source/reference.json --slurpfile codec "$codec" \
    -f recipe/grade.jq | jq -ce --arg label "$label" '.[] + {label:$label}' > "observed-grades/$label.grade.jsonl"
done
cat observed-grades/*.grade.jsonl > observed-grades/all.jsonl
jq -en --slurpfile reference source/reference.json --slurpfile grades observed-grades/all.jsonl \
  -f review/observe.jq raw/rows.jsonl > observed-summary.json
mapfile -t names < <(find source/scripts -name '*.json' -printf '%f\n' | LC_ALL=C sort)
later=$(cat raw/start.utc)
earlier=$(cat secondary-end.utc)
[[ "$later" > "$earlier" ]]
{
  for name in "${names[@]}"; do
    for arm in opener both; do
      for mode in trace plain; do
        cmp "raw/conditional-$arm/$mode/$name" "source/$arm/$mode/$name"
        cmp "raw/conditional-$arm/$mode/$name" "raw/revised-$arm/$mode/$name"
      done
    done
  done
  printf '%s\n' '8 conditional vs archived traced records byte-identical' \
    '8 conditional vs archived plain records byte-identical' \
    '8 revised vs conditional traced records byte-identical' \
    '8 revised vs conditional plain records byte-identical' \
    '16 traced records reduced to matching plain records by capture' \
    'Secondary raw capture ended before calibration began'
} > observed-readback.check
sha256sum capture.sha256 secondary-end.utc observed-summary.json observed-readback.check review/*.jq review/*.sh > observed.sha256
sha256sum --strict --quiet -c observed.sha256
