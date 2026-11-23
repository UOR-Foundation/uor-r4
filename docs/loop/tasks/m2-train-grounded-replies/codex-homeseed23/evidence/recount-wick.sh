#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
out=$(realpath -m "$2")
root=$(dirname "$r")
prior="$root/20261123-codex-homepara"
mkdir "$out"
cd "$out"
(cd "$r/results" && sha256sum --quiet --strict -c raw.sha256)
pieces=$(cut -c67- "$prior/capture/token-pieces.sha256")
sha256sum --quiet --strict -c "$prior/capture/token-pieces.sha256"
# Construct the independent scorer view only after model dispatch.
jq --slurpfile c "$r/capture/conditions.json" '($c[0]|INDEX(.id)) as $truth | .rows |= map(. + {home_entry_start:$truth[.id].home_entry_start})' "$r/capture/blind-writer-input.json" > scorer-input.json
for arm in native verified rival; do
  jq -c --arg arm "$arm" --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile inputs scorer-input.json -f "$prior/analysis/recount.jq" "$r/results/$arm.json" > "$arm.jsonl"
  jq -s --slurpfile conditions "$r/capture/conditions.json" --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile raw "$r/results/$arm.json" --slurpfile pieces "$pieces" -f "$r/analysis/paired.jq" "$arm.jsonl" > "$arm.json"
done
sha256sum *.json *.jsonl > recount.sha256
