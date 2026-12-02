#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed run}")
out=$(realpath -m "${2:?new destination}")
mkdir "$out"
old=$(dirname "$r")/20261123-codex-homeseed
pieces=$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json
for arm in clean persistent verified matching wrong; do
  prior=prior-persistent
  if [[ $arm == clean ]]; then prior=prior-clean; fi
  jq -s --slurpfile raw "$r/results/$arm.json" --slurpfile baseline "$r/results/$prior.json" --slurpfile oracle "$r/results/prior-transient.json" \
    --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile conditions "$r/capture/conditions.json" --slurpfile pieces "$pieces" \
    -f "$r/analysis/terminal-pairs.jq" "$r/recount/$arm.jsonl" > "$out/$arm.outcomes.json"
  jq -s --slurpfile grade "$r/grade/results/$arm.rows.json" -f "$old/analysis/cross-check.jq" "$r/recount/$arm.jsonl" > "$out/$arm.cross-check.json"
done
jq -n --slurpfile conditions "$r/capture/conditions.json" --slurpfile pieces "$pieces" \
  --slurpfile current "$r/capture/current-instruction-prompts.json" --slurpfile opposite "$r/capture/opposite-instruction-prompts.json" \
  --slurpfile matching "$r/results/matching.json" --slurpfile verified "$r/results/verified.json" --slurpfile wrong "$r/results/wrong.json" \
  --slurpfile baseline "$r/results/prior-persistent.json" -f "$r/analysis/witness-recount.jq" > "$out/witness-recount.json"
