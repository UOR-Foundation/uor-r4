#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
mkdir "$r/recount"
cd "$r/recount"
c="$r/capture"
for arm in positional content command other; do
  jq -c --arg arm "$arm" --slurpfile refs "$c/reference-final.json" --slurpfile conditions "$c/conditions.json" \
    --slurpfile primary "$c/primary-addresses.jsonl" --slurpfile other "$c/other-addresses.jsonl" \
    -f "$e/read-row.jq" "$r/results/$arm.json" > "$arm.jsonl"
  jq -s . "$arm.jsonl" > "$arm.json"
done
jq -s -f "$e/compare.jq" positional.json content.json command.json other.json > summary.json
sha256sum *.jsonl summary.json > recount.sha256
