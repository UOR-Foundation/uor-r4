#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
raw=$(realpath "${2:?raw streams}")
out=$(realpath -m "${3:?new recount directory}")
tok=${4:?frozen tokenizer}
mkdir "$out"
for arm in predecessor native correct swapped; do
  jq -ce --slurpfile tok "$tok" --slurpfile raw "$raw/$arm.json" -f "$r/analysis/independent.jq" \
    "$r/capture/v2/primary/reference.json" > "$out/$arm.json"
  jq -ce 'del(.rows)' "$out/$arm.json" > "$out/$arm.summary.json"
  jq -ce --slurpfile ref "$r/capture/v2/primary/reference.json" --slurpfile raw "$raw/$arm.json" \
    -f "$r/analysis/release-sites.jq" "$out/$arm.json" > "$out/$arm.sites.json"
  if [[ $arm == correct || $arm == swapped ]]; then
    jq -ce --slurpfile previous "$out/native.json" -f "$r/analysis/paired.jq" "$out/$arm.json" > "$out/$arm.delta.json"
  fi
done
cmp "$out/native.json" "$out/predecessor.json"
(cd "$out" && sha256sum *.json > recount.sha256 && sha256sum --strict --quiet -c recount.sha256)
