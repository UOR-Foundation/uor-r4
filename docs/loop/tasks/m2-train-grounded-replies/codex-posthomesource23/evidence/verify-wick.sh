#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed root}")
out=$(realpath -m "${2:?new output directory}")
mkdir "$out"
prev=$(dirname "$r")/20261123-codex-homeseed
pieces=$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json
for arm in native gated wrong-native wrong-gated; do
  base=${arm#wrong-}
  jq -s --arg arm "$arm" --slurpfile raw "$r/results/$arm.json" --slurpfile control "$r/results/$base.json" \
    --slurpfile positive "$r/results/gated.json" --slurpfile pieces "$pieces" --slurpfile reference "$r/capture/reference-with-history.json" \
    --slurpfile conditions "$r/capture/conditions.json" -f "$r/analysis/first-error.jq" "$r/recount/$arm.jsonl" > "$out/$arm.trace.json"
  jq -s --slurpfile grade "$r/grade/results/$arm.rows.json" -f "$prev/analysis/cross-check.jq" \
    "$r/recount/$arm.jsonl" > "$out/$arm.cross-check.json"
done
