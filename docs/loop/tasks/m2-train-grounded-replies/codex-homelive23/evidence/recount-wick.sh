#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
mkdir "$r/recount"
cd "$r/recount"
for arm in baseline auth wrong; do
  jq -c --arg arm "$arm" --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile inputs "$r/capture/home-writer-input.json" -f "$r/analysis/recount.jq" "$r/results/$arm.json" > "$arm.jsonl"
  jq -s . "$arm.jsonl" > "$arm.json"
done
jq -s -f "$r/analysis/counts.jq" baseline.json auth.json wrong.json > counts.json
sha256sum counts.json *.jsonl > recount.sha256
