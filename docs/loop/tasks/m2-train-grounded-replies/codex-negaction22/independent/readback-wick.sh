#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
c="$r/capture"
cd "$r/audit"
sha256sum -c FIT.sha256 dispatch-inputs.sha256 > fresh-fit.check
(cd "$r/results"; sha256sum -c inputs.sha256 raw.sha256) > fresh-raw.check
for arm in clause disabled carry-stop carry-home; do
  cmp "$r/results/prior-$arm.json" "$r/results/$arm.json"
done
mkdir fresh
for arm in clause action-buffer global-negator bound-negator carry-stop carry-home; do
  jq -e --arg arm "$arm" --slurpfile refs "$c/reference-final.json" \
    --slurpfile strict "$c/home-writer-input.json" --slurpfile frozen "$r/results/prior-clause.json" \
    -f score.jq "$r/results/$arm.json" > "fresh/$arm.json"
done
jq -es -L "$PWD" --slurpfile strict "$c/home-writer-input.json" --slurpfile stock stock-checked.json \
  --slurpfile refs "$c/reference-final.json" --slurpfile annotations "$c/action-annotations.json" \
  --slurpfile keys bank.json --slurpfile pieces token-pieces.json \
  -f treatments.jq fresh/{clause,action-buffer,global-negator,bound-negator,carry-stop,carry-home}.json > fresh/treatments.json
jq -e -f paired.jq fresh/treatments.json > fresh/paired.json
sha256sum fresh-fit.check fresh-raw.check fresh/*.json > fresh-audit.sha256
