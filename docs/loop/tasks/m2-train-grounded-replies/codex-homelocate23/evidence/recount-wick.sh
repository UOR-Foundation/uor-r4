#!/usr/bin/env bash
set -eu -o pipefail
r=$(realpath "$1")
mkdir "$r/recount"
cd "$r/recount"
for arm in supplied discovered job late; do
  jq -c --arg arm "$arm" --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile inputs "$r/capture/home-writer-input.json" -f "$r/analysis/recount.jq" "$r/results/$arm.json" > "$arm.jsonl"
  jq -s . "$arm.jsonl" > "$arm.json"
done
jq -s -f "$r/analysis/counts.jq" supplied.json discovered.json job.json late.json > counts.json
sha256sum *.jsonl counts.json > recount.sha256
