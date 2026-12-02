#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
raw=$(realpath "${2:?writer outputs}")
out=$(realpath -m "${3:?new score directory}")
c="${4:-$r/capture/primary}"
mkdir "$out"
(cd "$r/shared" && sha256sum --strict --quiet -c inherited.sha256)
for arm in predecessor native authenticated wrong-address; do
  jq -ce --slurpfile tok "$r/shared/tokenizer.json" --slurpfile raw "$raw/$arm.json" \
    -f "$r/shared/independent.jq" "$c/reference.json" > "$out/$arm.json"
  jq -ce --slurpfile tok "$r/shared/tokenizer.json" --slurpfile ref "$c/reference.json" \
    --slurpfile raw "$raw/$arm.json" --slurpfile rivals "$c/successor-rival.json" \
    -f "$r/analysis/path.jq" "$out/$arm.json" > "$out/$arm.path.json"
  jq -ce -f "$r/analysis/path-summary.jq" "$out/$arm.path.json" > "$out/$arm.summary.json"
done
for arm in authenticated wrong-address; do
  jq -ce --slurpfile baseline "$out/native.path.json" -f "$r/analysis/movement.jq" \
    "$out/$arm.path.json" > "$out/$arm.movement.json"
done
jq -ce --slurpfile predecessor "$raw/predecessor.json" --slurpfile auth "$raw/authenticated.json" \
  --slurpfile wrong "$raw/wrong-address.json" --slurpfile ref "$c/reference.json" \
  -f "$r/analysis/compare.jq" "$raw/native.json" > "$out/controls.json"
cmp "$out/native.json" "$out/predecessor.json"
(cd "$out" && sha256sum *.json > recount.sha256 && sha256sum --strict --quiet -c recount.sha256)
