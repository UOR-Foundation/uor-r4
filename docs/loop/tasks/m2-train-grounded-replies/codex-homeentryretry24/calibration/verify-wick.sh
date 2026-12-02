#!/usr/bin/env bash
set -euo pipefail
cd "${1:?calibration root}"
sha256sum --strict --quiet -c capture.sha256
codec=$(awk 'NR==4 {print $2}' recipe/inputs.sha256)
mkdir grades
for label in conditional-opener conditional-both revised-opener revised-both; do
  jq -c --arg label "$label" 'select(.label==$label) | {id,record,exit:0}' raw/rows.jsonl > "grades/$label.jsonl"
  jq -en --argjson test false --slurpfile raw "grades/$label.jsonl" \
    --slurpfile reference source/reference.json --slurpfile codec "$codec" \
    -f recipe/grade.jq | jq -ce --arg label "$label" '.[] + {label:$label}' > "grades/$label.grade.jsonl"
done
cat grades/*.grade.jsonl > grades/all.jsonl
jq -en --slurpfile reference source/reference.json --slurpfile grades grades/all.jsonl \
  -f recipe/readout.jq raw/rows.jsonl > readout.json
jq -e '.comparisons|all(.[]; all(.arms[]; .first_ids_equal and .first_physical_witnesses_equal and (.returned_ids_equal|not)))' \
  readout.json > compared.check
jq '{results,comparisons}' readout.json > summary.json
sha256sum capture.sha256 secondary-end.utc readout.json summary.json compared.check > evaluated.sha256
sha256sum --strict --quiet -c evaluated.sha256
