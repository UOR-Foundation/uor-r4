#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run}")
out=$(realpath -m "${2:?new output directory}")
mkdir "$out"
for cohort in primary bridge; do
  c="$r/capture"
  [[ $cohort == primary ]] || c="$c/bridge"
  [[ -f "$c/reference.json" ]] || continue
  for arm in ss ii; do
    jq -ce --slurpfile s "$r/results/$cohort/$arm.json" --slurpfile ref "$c/reference.json" \
      --slurpfile b "$c/blind.json" --slurpfile m "$c/manifest.json" --slurpfile v "$r/reader/state/tokenizer.json" \
      -f "$r/analysis/opener.jq" "$r/grades/$cohort/$arm.rows.json" > "$out/$cohort-$arm.opener.json"
  done
  jq -ce --slurpfile raw "$r/results/$cohort/ii.json" --slurpfile m "$c/manifest.json" \
    -f "$r/analysis/sources.jq" "$r/grades/$cohort/ii.rows.json" > "$out/$cohort.sources.json"
done
(cd "$out" && sha256sum *.json > readback.sha256)
