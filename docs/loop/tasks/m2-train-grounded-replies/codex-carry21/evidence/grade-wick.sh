#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
prior_recipes=$(realpath "$3")
old="$(dirname "$run")/20261121-codex-post-home-intent"
tokenizer=/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json
tool="$run/independent/target/release"
policies=(baseline job-neutral form history both)
mkdir "$out"
cd "$out"
"$tool/check-job-source" --entry "$tokenizer" "$run/capture" "$run/capture/dispatch.json" 192 > job-source.json
"$tool/grade-release" --relocated-carry "$tokenizer" "$run/capture" "$run/results" grades.json
jq -f "$recipes/outcomes.jq" grades.json > outcomes.json
jq --slurpfile manifest "$old/capture/manifest.json" -f "$prior_recipes/addresses.jq" "$old/results/baseline.json" > calibration.json
jq 'map(if .intent=="near" or .intent=="away" then .intent="extend" else . end)' "$run/capture/manifest.json" > binary-labels.json
jq --slurpfile manifest binary-labels.json -f "$prior_recipes/addresses.jq" "$run/results/baseline.json" > signatures.json
jq --slurpfile cal calibration.json -f "$prior_recipes/transfer.jq" signatures.json > signature-transfer.json
jq --slurpfile manifest "$run/capture/manifest.json" --slurpfile plan "$run/capture/placement-captured.json" -f "$recipes/placement.jq" signatures.json > placement.json
jq --slurpfile manifest "$run/capture/manifest.json" --slurpfile transfer signature-transfer.json -f "$recipes/compare.jq" placement.json > paired-summary.json
for p in "${policies[@]}"; do
  jq --arg policy "$p" --slurpfile grades grades.json --slurpfile spans "$run/capture/source-spans.json" -f "$recipes/carry.jq" "$run/results/$p.json" > "$p-traces.json"
  jq --arg policy "$p" --slurpfile grades grades.json --slurpfile spans "$run/capture/source-spans.json" -f "$recipes/pass-trace.jq" "$run/results/$p.json" > "$p-passes.json"
  jq -f "$recipes/pass-overview.jq" "$p-passes.json" > "$p-pass-overview.json"
done
jq --slurpfile job job-neutral-traces.json --slurpfile form form-traces.json --slurpfile hist history-traces.json --slurpfile both both-traces.json -f "$recipes/steps.jq" grades.json > carry-summary.json
sha256sum "$tool/grade-release" "$tokenizer" "$run/capture/manifest.json" "$run/capture/home-writer-input.json" "$old/results/baseline.json" ./*.json > grade.sha256
