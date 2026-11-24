#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick root}")
raw=$(realpath "${2:?raw writer streams}")
out=$(realpath -m "${3:?new destination}")
c="${4:-$r/capture/primary}"
mkdir "$out"
for arm in native authenticated wrong-address; do
  jq -ce --slurpfile ref "$c/reference.json" --slurpfile tok "$r/shared/tokenizer.json" \
    -f "$r/analysis/value-entry.jq" "$raw/$arm.json" > "$out/$arm.json"
done
(cd "$out" && sha256sum *.json > values.sha256)
