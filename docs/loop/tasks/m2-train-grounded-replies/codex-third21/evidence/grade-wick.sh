#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
results=$(realpath "${3:-$run/results}")
capture="$run/capture"
tok=/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json
bin="$run/independent/target/release"
mkdir "$out"
cd "$out"
"$bin/check-job-source" --entry "$tok" "$capture" "$capture/dispatch.json" 128 > job-source.json
"$bin/grade-release" --third-period "$tok" "$capture" "$results" grades.json
for arm in native stored-nothing stored-home populated-nothing populated-home; do
  jq --arg policy "$arm" --slurpfile grades grades.json -f "$recipes/trace.jq" "$results/$arm.json" > "$arm-rows.json"
  jq --slurpfile base "$results/native.json" -f "$recipes/causality.jq" "$results/$arm.json" > "$arm-parity.json"
done
for report in summarize pairs; do
  jq -n --slurpfile native native-rows.json --slurpfile sn stored-nothing-rows.json --slurpfile sh stored-home-rows.json \
    --slurpfile pn populated-nothing-rows.json --slurpfile ph populated-home-rows.json -f "$recipes/$report.jq" > "$report.json"
done
mv summarize.json outcomes.json
jq --slurpfile manifest "$capture/manifest.json" -f "$recipes/paired-queries.jq" "$results/native.json" > paired-queries.json
sha256sum ./*.json > grade.sha256
