#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
out=$(realpath -m "$2")
mkdir "$out"
for arm in native verified rival; do
  jq -s --slurpfile grade "$r/grade/results/$arm.rows.json" -f "$r/analysis/cross-check.jq" "$r/recount/$arm.jsonl" > "$out/$arm.cross-check.json"
done
jq --slurpfile native "$r/results/native.json" --slurpfile rival "$r/results/rival.json" -f "$r/analysis/isolation.jq" "$r/results/verified.json" > "$out/isolation.json"
jq -e '.rows==.reader_equal and .rows==.prompt_equal and .rows==.prefix_equal' "$out/isolation.json" >/dev/null
