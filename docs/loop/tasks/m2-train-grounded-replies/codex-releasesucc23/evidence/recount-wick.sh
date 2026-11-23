#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e="$r/analysis"
mkdir "$r/recount"
cd "$r/recount"
arms=(baseline block handoff both wrong address)
for arm in "${arms[@]}"; do
  jq -c --arg arm "$arm" --slurpfile refs "$r/capture/reference-final.json" --slurpfile conditions "$r/capture/conditions.json" --slurpfile primary "$r/capture/primary-addresses.jsonl" --slurpfile inputs "$r/capture/home-writer-input.json" -f "$e/row.jq" "$r/results/$arm.json" > "$arm.jsonl"
  jq -s . "$arm.jsonl" > "$arm.json"
done
jq -s -f "$e/summary.jq" "${arms[@]/%/.json}" > summary.json
sha256sum summary.json *.jsonl > recount.sha256
