#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
c="$r/capture"
audit="$r/audit"
cd "$audit"
sha256sum -c FIT.sha256 dispatch-inputs.sha256 > fresh-fit.check
(cd "$r/results" && sha256sum -c inputs.sha256 raw.sha256) > fresh-raw.check
mkdir fresh
for arm in nothing home native carry disabled inverted carry-stop carry-home; do
  jq -e --arg arm "$arm" --slurpfile refs "$c/reference-final.json" \
    --slurpfile strict "$c/home-writer-input.json" --slurpfile frozen "$r/results/prior-nothing.json" \
    -f score.jq "$r/results/$arm.json" > "fresh/$arm.json"
  jq -e -f outcomes.jq "fresh/$arm.json" > "fresh/$arm.summary.json"
done
jq -n --slurpfile stop fresh/carry-stop.json --slurpfile home fresh/carry-home.json \
  --slurpfile carry fresh/carry.json --slurpfile off fresh/disabled.json --slurpfile invert fresh/inverted.json \
  --slurpfile stock stock-checked.json --slurpfile strict "$c/home-writer-input.json" \
  --slurpfile diffs "$c/user-intent-diff.json" --slurpfile keys bank-check.json \
  -f treatments.jq > fresh/treatments.json
jq -e -f receipt-summary.jq fresh/treatments.json > fresh/receipt-summary.json
sha256sum fresh-fit.check fresh-raw.check fresh/*.json > fresh-audit.sha256
