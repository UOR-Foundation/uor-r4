#!/usr/bin/env bash
set -euo pipefail

run=/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-source-finish
audit="$run/audit"
capture="$run/capture-combined"
results="$run/results"

cd "$audit"
sha256sum --strict -c FIT.sha256 > postrun-fit.check
sha256sum --strict -c dispatch-inputs.sha256 > postrun-inputs.check
cd "$results"
sha256sum --strict -c raw.sha256 > "$audit/postrun-raw.check"

frozen="$results/prior-bound-negator.json"
cmp "$frozen" "$results/bound-negator.json" > "$audit/frozen-fresh-parity.check"
mkdir "$audit/fresh"
for arm in bound-negator resolve-source defer-finish source-finish wrong-address early-finish; do
  jq -e --arg arm "$arm" \
    --slurpfile refs "$capture/reference-final.json" \
    --slurpfile spans "$capture/source-spans.json" \
    --slurpfile strict "$capture/home-writer-input.json" \
    --slurpfile frozen "$frozen" \
    -f "$audit/score.jq" "$results/$arm.json" > "$audit/fresh/$arm.json"
done
jq -es 'add' "$audit"/fresh/*.json | jq -e -f "$audit/summary.jq" > "$audit/summary.json"

cd "$audit"
sha256sum postrun-fit.check postrun-inputs.check postrun-raw.check frozen-fresh-parity.check \
  fresh/*.json summary.json > READBACK.sha256
sha256sum --strict -c READBACK.sha256
