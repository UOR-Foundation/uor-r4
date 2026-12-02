#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?root}")
raw=$(realpath "${2:?four streams}")
out=$(realpath -m "${3:?new destination}")
mkdir "$out"
jq -ce --slurpfile native "$raw/native.json" --slurpfile stop "$raw/stop.json" --slurpfile home "$raw/home.json" \
  -f "$r/analysis/same-action.jq" "$r/capture/primary/reference.json" > "$out/same-action.json"
(cd "$out" && sha256sum same-action.json > same-action.sha256)
