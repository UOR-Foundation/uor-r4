#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed root}")
out=$(realpath -m "${2:?new directory}")
mkdir "$out"
old=$(dirname "$r")/20261123-codex-homeseed
pieces=$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json
for arm in clean swap check swap-check; do
  case "$arm" in swap*) off=swap;; *) off=clean;; esac
  jq -s --slurpfile raw "$r/results/$arm.json" --slurpfile clean "$r/results/clean.json" \
    --slurpfile unobserved "$r/results/$off.json" --slurpfile pieces "$pieces" --slurpfile conditions "$r/capture/conditions.json" \
    --slurpfile reference "$r/capture/reference-with-history.json" -f "$r/analysis/paired-actions.jq" "$r/recount/$arm.jsonl" > "$out/$arm.outcomes.json"
  jq -s --slurpfile grade "$r/grade/results/$arm.rows.json" -f "$old/analysis/cross-check.jq" "$r/recount/$arm.jsonl" > "$out/$arm.cross-check.json"
done
