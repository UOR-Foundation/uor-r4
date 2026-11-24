#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed root}")
out=$(realpath -m "${2:?new directory}")
mkdir "$out"
prior=$(dirname "$r")/20261123-codex-homeseed
pieces=$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json
for arm in clean-gated clean-extra wrong-gated wrong-extra cap-gated cap-extra; do
  jq -s --arg arm "$arm" --slurpfile raw "$r/results/$arm.json" --slurpfile baseline "$r/results/${arm%-*}-gated.json" \
    --slurpfile clean "$r/results/clean-gated.json" --slurpfile oracle "$r/results/prior-fallback.json" \
    --slurpfile pieces "$pieces" --slurpfile reference "$r/capture/reference-with-history.json" --slurpfile conditions "$r/capture/conditions.json" \
    -f "$r/analysis/outcomes.jq" "$r/recount/$arm.jsonl" > "$out/$arm.outcomes.json"
  jq -s --slurpfile grade "$r/grade/results/$arm.rows.json" -f "$prior/analysis/cross-check.jq" \
    "$r/recount/$arm.jsonl" > "$out/$arm.cross-check.json"
done
