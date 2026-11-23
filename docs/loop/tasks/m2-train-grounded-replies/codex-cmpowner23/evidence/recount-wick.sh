#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1"); e=$(cd "$(dirname "$0")" && pwd)
mkdir "$r/recount"
cd "$r/recount"
arms=(baseline owner supply both wrong owner_wrong)
for arm in "${arms[@]}"; do
  jq -c --arg arm "$arm" --slurpfile refs "$r/capture/reference-final.json" --slurpfile conditions "$r/capture/conditions.json" \
    --slurpfile primary "$r/capture/primary-addresses.jsonl" -f "$e/row.jq" "$r/results/$arm.json" > "$arm.jsonl"
  jq -s . "$arm.jsonl" > "$arm.json"
done
jq -s -f "$e/summary.jq" "${arms[@]/%/.json}" > summary.json
jq -s -f "$e/action-sign.jq" "${arms[@]/%/.json}" > action-sign.json
jq --slurpfile correct "$r/capture/correct-addresses.jsonl" --slurpfile wrong "$r/capture/wrong-addresses.jsonl" -f "$e/foil.jq" "$r/capture/conditions.json" > foil.json
jq -f "$e/residual.jq" both.json > residual.json
bash "$e/trajectory-wick.sh" "$r"
sha256sum summary.json action-sign.json foil.json residual.json trajectory.json *.jsonl > recount.sha256
