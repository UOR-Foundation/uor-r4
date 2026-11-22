#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?provide the Wick run}")
repo=$(realpath "${2:?provide the audited source tree}")
audit="$run/audit"
capture="$run/capture"
checks="$repo/docs/labs/question-causal-state"
(
  cd "$capture"
  sha256sum -c CAPTURE.sha256 > "$audit/capture-check.txt"
)
cd "$audit"
jq -n -L "$audit/tools" \
  --slurpfile manifest "$capture/manifest.json" \
  --slurpfile dispatch "$capture/home-writer-input.json" \
  --slurpfile addresses "$capture/checked-dispatch.json" \
  --slurpfile home "$capture/home-source-spans.json" \
  --slurpfile cap "$capture/reference-cap-check.json" \
  --slurpfile historical "$capture/past-capture-index.json" \
  --slurpfile records "$capture/records.jsonl" \
  --slurpfile gold gold.json --slurpfile train_turns train-turns.json \
  --slurpfile train_values train-values.json \
  -f "$checks/third-period-audit/cohort.jq" > cohort.json
jq -ne -L tools --slurpfile dispatch "$capture/home-writer-input.json" \
  --slurpfile spans "$capture/home-source-spans.json" --slurpfile gold gold.json \
  -f tools/source-addresses.jq > source-addresses.json
