#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed run}")
out=$(realpath -m "${2:?new directory}")
roots=$(dirname "$r")
mkdir "$out"
for arm in native span wrong; do
  grade="$r/grade/results/$arm.rows.json"
  jq -f "$r/analysis/retry.jq" "$r/results/$arm.json" > "$out/$arm.retry.json"
  jq -s --slurpfile grade "$grade" -f "$roots/20261123-codex-homeseed/analysis/cross-check.jq" "$r/recount/$arm.jsonl" > "$out/$arm.cross-check.json"
  jq -s --slurpfile grade "$grade" --slurpfile cond "$r/capture/conditions.json" \
    --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile raw "$r/results/$arm.json" \
    --slurpfile tokens "$roots/20261122-codex-negator-action/audit/token-pieces.json" \
    -f "$roots/20261123-codex-retryseed/analysis/movement.jq" "$r/recount/$arm.jsonl" > "$out/$arm.movement.json"
  jq -s --slurpfile base "$r/recount/native.jsonl" --slurpfile native "$r/results/native.json" \
    --slurpfile raw "$r/results/$arm.json" --slurpfile conditions "$r/capture/conditions.json" \
    --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile tokens "$roots/20261122-codex-negator-action/audit/token-pieces.json" \
    -f "$r/analysis/handoff.jq" "$r/recount/$arm.jsonl" > "$out/$arm.handoff.json"
done
jq --slurpfile native "$r/results/native.json" --slurpfile wrong "$r/results/wrong.json" \
  -f "$r/analysis/isolation.jq" "$r/results/span.json" > "$out/isolation.json"
