#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
mkdir "$root/recount"
cd "$root/recount"
for arm in native correct neutral; do
  jq -c --slurpfile refs "$root/capture/reference-final.json" -f "$e/recount-row.jq" "$root/results/$arm.json" > "$arm.jsonl"
  jq -s . "$arm.jsonl" > "$arm.json"
done
jq -s -f "$e/recount-summary.jq" native.json correct.json neutral.json > summary.json
sha256sum summary.json *.jsonl > recount.sha256
