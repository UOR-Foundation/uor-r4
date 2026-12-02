#!/usr/bin/env bash
set -euo pipefail
run=/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-first-role
audit="$run/audit"
pieces=/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-negator-action/audit/token-pieces.json
capture="$run/capture"
results="$run/results"
cd "$audit"
sha256sum --strict -c FIT.sha256 > postrun-fit.check
sha256sum --strict -c dispatch-inputs.sha256 packet-sources.sha256 > postrun-inputs.check
(cd "$results" && sha256sum --strict -c inputs.sha256 raw.sha256) > postrun-raw.check
cmp "$results/prior-source-finish.json" "$results/source-finish.json" > frozen-fresh-parity.check
mkdir fresh
for arm in source-finish first-neutral first-role first-inverted first-job first-home first-stored; do
  jq -e --arg arm "$arm" --slurpfile refs "$capture/reference-final.json" \
    --slurpfile spans "$capture/source-spans.json" --slurpfile strict "$capture/home-writer-input.json" \
    --slurpfile orders "$capture/order-annotations.json" --slurpfile pieces "$pieces" \
    -f score.jq "$results/$arm.json" > "fresh/$arm.json"
done
jq -es 'add' fresh/*.json | jq -e -f summary.jq > summary.json
jq -es 'add' fresh/*.json | jq -e -f contrasts.jq > contrasts.json
sha256sum postrun-fit.check postrun-inputs.check postrun-raw.check frozen-fresh-parity.check \
  fresh/*.json summary.json contrasts.json > READBACK.sha256
sha256sum --strict -c READBACK.sha256
