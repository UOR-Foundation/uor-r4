#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run}")
out=$(realpath -m "${2:?new directory}")
mkdir "$out"
for f in "$r"/grades/release/*.rows.json; do
  arm=$(basename "$f" .rows.json)
  jq -ce --slurpfile raw "$r/results/release/$arm.json" --slurpfile ref "$r/capture/release/reference.json" \
    -f "$r/analysis/home-progress.jq" "$f" > "$out/$arm.json"
done
(cd "$out" && sha256sum *.json > readback.sha256)
