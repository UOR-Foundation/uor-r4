#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
capture=$(realpath "${3:-$run/capture}")
results=$(realpath "${4:-$run/results}")
recipes=$(cd "$(dirname "$0")" && pwd)
tok=/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json
bin="$run/independent/target/release"
mkdir "$out"
cd "$out"
"$bin/check-job-source" --entry "$tok" "$capture" "$capture/dispatch.json" 192 > job-source.json
"$bin/grade-release" --source-witness "$tok" "$capture" "$results" grades.json
for arm in off verified absent wrong-address; do
  jq --arg policy "$arm" --slurpfile grades grades.json --slurpfile spans "$capture/source-spans.json" -f "$recipes/trace.jq" "$results/$arm.json" > "$arm-rows.json"
  jq --arg policy "$arm" --slurpfile off "$results/off.json" -f "$recipes/invariants.jq" "$results/$arm.json" > "$arm-parity.json"
  jq -f "$recipes/summary.jq" "$arm-rows.json" > "$arm-counts.json"
done
jq -n --slurpfile off off-rows.json --slurpfile verified verified-rows.json --slurpfile absent absent-rows.json --slurpfile wrong wrong-address-rows.json -f "$recipes/paired.jq" > paired.json
sha256sum ./*.json > grade.sha256
