#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run}")
dest=$(realpath -m "${2:?new output root}")
mkdir "$dest"
for cohort in primary bridge; do
  [[ -d "$r/grades/$cohort" ]] || continue
  c="$r/capture"
  [[ $cohort == primary ]] || c="$c/bridge"
  for arm in ss si is ii; do
    jq -ce --slurpfile raw "$r/results/$cohort/$arm.json" --slurpfile ref "$c/reference.json" \
      --slurpfile v "$r/reader/state/tokenizer.json" -f "$r/analysis/boundaries.jq" \
      "$r/grades/$cohort/$arm.rows.json" > "$dest/$cohort-$arm.json"
  done
  jq -nce --slurpfile ss "$r/grades/$cohort/ss.rows.json" --slurpfile si "$r/grades/$cohort/si.rows.json" \
     --slurpfile is "$r/grades/$cohort/is.rows.json" --slurpfile ii "$r/grades/$cohort/ii.rows.json" \
     -f "$r/analysis/paired.jq" > "$dest/$cohort-paired.json"
done
(cd "$dest" && sha256sum *.json > boundaries.sha256)
