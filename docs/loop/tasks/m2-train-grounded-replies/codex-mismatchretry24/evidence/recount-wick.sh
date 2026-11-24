#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
out=$(realpath -m "$2")
s=$(dirname "$r")/20261123-codex-homepara
mkdir "$out"
cd "$out"
(cd "$r/results" && sha256sum --strict --quiet -c inputs.sha256 raw.sha256)
# Reconstruct the scorer's source view after dispatch; independently find full values
# inside the original role intervals and reject disagreement with labeled coordinates.
jq --slurpfile c "$r/capture/conditions.json" '($c[0]|INDEX(.id)) as $truth | .rows |= map(. + {home_entry_start:$truth[.id].home_entry_start})' "$r/capture/blind-writer-input.json" > scorer-input.json
for arm in clean-off clean-on transient-off transient-on persistent-off persistent-on; do
 jq -c --arg arm "$arm" --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile inputs scorer-input.json -f "$s/analysis/recount.jq" "$r/results/$arm.json" > "$arm.jsonl"
done
sha256sum *.jsonl *.json > recount.sha256
