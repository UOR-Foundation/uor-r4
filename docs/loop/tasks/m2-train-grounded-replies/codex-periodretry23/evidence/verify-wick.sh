#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed root}")
out=$(realpath -m "${2:?new evidence directory}")
mkdir "$out"
prev=$(dirname "$r")/20261123-codex-homeseed
pieces=$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json
for arm in native native-wrong job job-wrong gated gated-wrong gated-home-rival; do
  case "$arm" in *-wrong) base=native-wrong;; *) base=native;; esac
  jq -s --slurpfile raw "$r/results/$arm.json" --slurpfile base "$r/results/$base.json" \
    --slurpfile pieces "$pieces" --slurpfile conditions "$r/capture/conditions.json" \
    -f "$r/analysis/transitions.jq" "$r/recount/$arm.jsonl" > "$out/$arm.transitions.json"
  jq -s --slurpfile grade "$r/grade/results/$arm.rows.json" -f "$prev/analysis/cross-check.jq" \
    "$r/recount/$arm.jsonl" > "$out/$arm.cross-check.json"
done
jq -n -f "$r/analysis/paired.jq" "$r"/recount/*.jsonl > "$out/paired.json"
