#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
mkdir "$r/recount"
cd "$r/recount"
for arm in baseline native allow block; do
  jq -c --arg arm "$arm" --slurpfile refs "$r/capture/reference-final.json" --slurpfile conditions "$r/capture/conditions.json" \
    -f "$e/row.jq" "$r/results/$arm.json" > "$arm.jsonl"
  jq -s . "$arm.jsonl" > "$arm.json"
done
jq -s -f "$e/summary.jq" baseline.json native.json allow.json block.json > summary.json
sha256sum summary.json *.jsonl > recount.sha256
