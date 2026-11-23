#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1"); e=$(cd "$(dirname "$0")" && pwd)
mkdir "$r/recount"
cd "$r/recount"
arms=(baseline unique correct wrong)
for arm in "${arms[@]}"; do
  jq -c --arg arm "$arm" --slurpfile refs "$r/capture/reference-final.json" --slurpfile conditions "$r/capture/conditions.json" \
    --slurpfile primary "$r/capture/primary-addresses.jsonl" -f "$e/row.jq" "$r/results/$arm.json" > "$arm.jsonl"
  jq -s . "$arm.jsonl" > "$arm.json"
done
jq -s -f "$e/summary.jq" "${arms[@]/%/.json}" > summary.json
jq -s -f "$e/action-sign.jq" "${arms[@]/%/.json}" > action-sign.json
jq -f "$e/residual.jq" unique.json > residual.json
bash "$e/trajectory-wick.sh" "$r"
sha256sum summary.json action-sign.json residual.json trajectory.json pair-trajectories.json *.jsonl > recount.sha256
