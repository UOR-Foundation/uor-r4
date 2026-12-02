#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed root}")
out=$(realpath -m "${2:?new directory}")
mkdir "$out"
old=$(dirname "$r")/20261123-codex-homeseed
pieces=$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json
for arm in clean-off clean-on transient-off transient-on persistent-off persistent-on; do
  off=${arm%-*}-off
  jq -s --arg arm "$arm" --slurpfile raw "$r/results/$arm.json" --slurpfile off "$r/results/$off.json" \
    --slurpfile clean "$r/results/clean-off.json" --slurpfile trans "$r/results/transient-on.json" \
    --slurpfile oracle "$r/results/prior-fallback.json" --slurpfile pieces "$pieces" --slurpfile conditions "$r/capture/conditions.json" \
    --slurpfile refs "$r/capture/reference-with-history.json" -f "$r/analysis/paired-actions.jq" "$r/recount/$arm.jsonl" > "$out/$arm.outcomes.json"
  jq -s --slurpfile grade "$r/grade/results/$arm.rows.json" -f "$old/analysis/cross-check.jq" "$r/recount/$arm.jsonl" > "$out/$arm.cross-check.json"
done
