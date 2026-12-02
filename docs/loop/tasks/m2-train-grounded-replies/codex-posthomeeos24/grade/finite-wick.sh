#!/usr/bin/env bash
set -euo pipefail
g=$(cd "$(dirname "$0")" && pwd)
r=$(dirname "$g")
past="$(dirname "$r")/20261124-codex-stmtrelease"
out=$(realpath -m "${1:?fresh synthetic grade directory}")
mkdir "$out"
tokenizer=$(awk 'NR==3{print $2}' "$past/capture/frozen-inputs.sha256")
jq '.model.vocab | to_entries | map({key:(.value|tostring),value:.key}) | from_entries' "$tokenizer" > "$out/vocab.json"
jq -e -L "$g" --slurpfile vocab "$out/vocab.json" --slurpfile archive "$past/results/release/correct.json" \
  --slurpfile donor "$past/release/donors.json" -f "$g/calibration.jq" "$past/capture/release/reference.json" \
  > "$out/calibrations.json"
(cd "$out" && sha256sum vocab.json calibrations.json > FINITE.sha256)
