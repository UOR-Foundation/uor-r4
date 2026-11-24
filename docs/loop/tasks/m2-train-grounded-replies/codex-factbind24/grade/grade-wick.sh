#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run}")
raw=$(realpath "${2:?collected results}")
dest=$(realpath -m "${3:?new grades directory}")
mkdir "$dest"
for cohort in primary bridge; do
  c="$r/capture"
  if [[ $cohort == bridge ]]; then
    c="$c/bridge"
    if [[ ! -f "$c/reference.json" ]]; then continue; fi
  fi
  out="$dest/$cohort"
  rec="$raw/$cohort"
  mkdir "$out"
  (cd "$rec" && sha256sum --strict --quiet -c raw.sha256)
  jq -e --slurpfile b "$c/blind.json" --slurpfile s "$c/spans.json" --slurpfile roles "$c/roles.json" \
    -f "$r/capture/verify-pairs.jq" "$c/reference.json" >/dev/null
  for arm in ss si is ii; do
    jq -ce --arg arm "$arm" --slurpfile raw "$rec/$arm.json" --slurpfile blind "$c/blind.json" \
      -f "$r/grade/grade.jq" "$c/reference.json" > "$out/$arm.rows.json"
    jq -ce -f "$r/grade/summarize.jq" "$out/$arm.rows.json" > "$out/$arm.summary.json"
  done
  jq -nc 'inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}' "$rec"/client/*.json > "$out/client-map.tmp"
  jq -nc 'inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}' "$c"/transcripts/*.json > "$out/stock-map.tmp"
  jq -ce --slurpfile c "$out/client-map.tmp" --slurpfile s "$out/stock-map.tmp" --slurpfile ii "$rec/ii.json" \
    --slurpfile b "$c/blind.json" --slurpfile manifest "$c/manifest.json" -f "$r/grade/ordinary.jq" "$c/reference.json" > "$out/ordinary-parity.json"
  rm "$out/client-map.tmp" "$out/stock-map.tmp"
done
(cd "$dest" && sha256sum */*.json > graded.sha256 && sha256sum --strict --quiet -c graded.sha256)
