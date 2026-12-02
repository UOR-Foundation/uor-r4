#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed root}")
raw=$(realpath "${2:?raw writer streams}")
out=$(realpath -m "${3:?new output directory}")
c="${4:-$r/capture/primary}"
mkdir "$out"
(cd "$r/shared" && sha256sum --strict --quiet -c inherited.sha256)
for arm in predecessor native job home; do
  jq -ce --slurpfile raw "$raw/$arm.json" --slurpfile tok "$r/shared/tokenizer.json" \
    -f "$r/shared/independent.jq" "$c/reference.json" > "$out/$arm.json"
  jq -ce --slurpfile raw "$raw/$arm.json" --slurpfile tok "$r/shared/tokenizer.json" \
    --slurpfile ref "$c/reference.json" --slurpfile rivals "$c/successor-rival.json" \
    -f "$r/shared/successor-path.jq" "$out/$arm.json" > "$out/$arm.prefix.json"
  jq -ce --slurpfile raw "$raw/$arm.json" --slurpfile ref "$c/reference.json" \
    --slurpfile tok "$r/shared/tokenizer.json" -f "$r/analysis/span.jq" "$out/$arm.prefix.json" > "$out/$arm.path.json"
  jq -ce -f "$r/analysis/summary.jq" "$out/$arm.path.json" > "$out/$arm.summary.json"
done
for arm in job home; do
  jq -ce --slurpfile baseline "$out/native.path.json" -f "$r/analysis/movement.jq" "$out/$arm.path.json" > "$out/$arm.movement.json"
done
jq -ce --slurpfile ref "$c/reference.json" --slurpfile old "$raw/predecessor.json" \
  --slurpfile job "$raw/job.json" --slurpfile home "$raw/home.json" -f "$r/analysis/compare.jq" \
  "$raw/native.json" > "$out/controls.json"
for analysis in paired-rows example; do
  jq -ce --slurpfile original "$out/job.path.json" --slurpfile rival "$out/home.path.json" \
    -f "$r/analysis/$analysis.jq" "$out/native.path.json" > "$out/$analysis.json"
done
cmp "$out/native.json" "$out/predecessor.json"
(cd "$out" && sha256sum *.json > recount.sha256 && sha256sum --strict --quiet -c recount.sha256)
