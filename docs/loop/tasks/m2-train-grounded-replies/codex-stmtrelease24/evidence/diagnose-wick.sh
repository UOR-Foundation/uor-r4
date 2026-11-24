#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
l=${2:?lane}
raw=$(realpath "${3:?measured root}")
g=$(realpath "${4:?grades}")
out=$(realpath -m "${5:?new directory}")
mkdir "$out"
v="$(dirname "$r")/20261124-codex-factbind/reader/state/tokenizer.json"
c="$r/capture/$l"
if [[ $l == statement ]]; then
  jq -nce --slurpfile before "$g/baseline.rows.json" --slurpfile after "$g/candidate.rows.json" --slurpfile ref "$c/reference.json" \
    --slurpfile v "$v" --slurpfile o "$g/candidate-ordinary.json" -f "$r/analysis/statement-delta.jq" > "$out/statement-delta.json"
else
  for f in "$g"/*.rows.json; do
    arm=$(basename "$f" .rows.json)
    other=$arm
    case "$arm" in *correct) other=${arm%correct}swapped;; *swapped) other=${arm%swapped}correct;; esac
    jq -nce --slurpfile raw "$raw/$arm.json" --slurpfile refs "$c/reference.json" --slurpfile comp "$g/release-check.json" \
      --slurpfile v "$v" --slurpfile base "$raw/native.json" --slurpfile mate_raw "$raw/$other.json" --slurpfile grade "$f" \
      -f "$r/analysis/release-delta.jq" > "$out/$arm-delta.json"
  done
fi
(cd "$out" && sha256sum *.json > diagnosis.sha256)
