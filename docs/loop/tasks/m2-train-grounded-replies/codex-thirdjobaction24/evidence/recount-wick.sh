#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick root}")
raw=$(realpath "${2:?raw streams}")
out=$(realpath -m "${3:?new destination}")
c=${4:-$r/capture/primary}
mkdir "$out"
(cd "$r/shared" && sha256sum --strict --quiet -c inherited.sha256)
for arm in predecessor native stop home; do
  jq -ce --slurpfile raw "$raw/$arm.json" --slurpfile tok "$r/shared/tokenizer.json" \
    -f "$r/analysis/readback.jq" "$c/reference.json" > "$out/$arm.json"
done
jq -ce --slurpfile prior "$raw/predecessor.json" --slurpfile stop "$raw/stop.json" \
  --slurpfile home "$raw/home.json" --slurpfile ref "$c/reference.json" \
  --from-file "$r/analysis/prefix.jq" <(jq -c '.rows' "$raw/native.json") > "$out/controls.json"
for view in rows movement correct swapped; do
  jq -ce --arg which "$view" --slurpfile stop "$out/stop.json" --slurpfile home "$out/home.json" \
    -f "$r/analysis/paired.jq" "$out/native.json" > "$out/$view.json"
done
for arm in predecessor native stop home correct swapped; do
  jq -ce -f "$r/analysis/summarize.jq" "$out/$arm.json" > "$out/$arm.summary.json"
done
jq -ce --slurpfile ref "$c/reference.json" -f "$r/analysis/native-route.jq" "$out/native.json" > "$out/native-route.json"
jq -ce --slurpfile fixed_stop "$out/stop.json" --slurpfile fixed_home "$out/home.json" \
  --slurpfile ref "$c/reference.json" -f "$r/analysis/actions.jq" "$out/native.json" > "$out/actions.json"
jq -ce --slurpfile correct "$out/correct.json" --slurpfile swapped "$out/swapped.json" \
  --slurpfile ref "$c/reference.json" -f "$r/analysis/examples.jq" "$out/native.json" > "$out/examples.json"
(cd "$out" && sha256sum *.json > recount.sha256 && sha256sum --strict --quiet -c recount.sha256)
