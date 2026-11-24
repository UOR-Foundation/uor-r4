#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick root}")
raw=$(realpath "${2:?raw streams}")
traces=$(realpath "${3:?independent traces}")
out=$(realpath -m "${4:?new output directory}")
c="${5:-$r/capture/primary}"
mkdir "$out"
for arm in job home; do
  jq -ce --arg role "$arm" --slurpfile ref "$c/reference.json" --slurpfile raw "$raw/$arm.json" \
    -f "$r/analysis/release-source.jq" "$traces/$arm.path.json" > "$out/$arm.release.json"
done
(cd "$out" && sha256sum *.json > release.sha256)
