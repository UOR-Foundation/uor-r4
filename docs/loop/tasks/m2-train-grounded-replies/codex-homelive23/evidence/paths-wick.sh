#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
cd "$r/recount"
temp=$(mktemp -d "$r/paths.XXXXXX")
for arm in baseline auth wrong; do
  jq -c -f "$r/analysis/paths.jq" "$r/results/$arm.json" > "$temp/$arm.jsonl"
done
for arm in auth wrong; do
  jq -cn --slurpfile base "$temp/baseline.jsonl" --slurpfile test "$temp/$arm.jsonl" -f "$r/analysis/paths-compare.jq" > "path-$arm.json"
done
jq -s --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile conditions "$r/capture/conditions.json" -f "$r/analysis/paired.jq" baseline.json auth.json wrong.json > paired.json
sha256sum counts.json trajectories.json path-{auth,wrong}.json paired.json *.jsonl > recount.sha256
