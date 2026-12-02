#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
tool="$run/independent/target/release"
capture="$run/capture"
tokenizer=/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json
mkdir "$out"
cd "$out"
"$tool/check-job-source" --entry "$tokenizer" "$capture" "$capture/dispatch.json" 192 > job-source.json
"$tool/grade-release" --home-factorial "$tokenizer" "$capture" "$run/results" grades.json
jq -f "$recipes/overview.jq" grades.json > overview.json
for policy in baseline copy release both; do
  jq --arg policy "$policy" --slurpfile grade grades.json -f "$recipes/release-reads.jq" "$run/results/$policy.json" > "$policy-reads.json"
done
jq --slurpfile base baseline-reads.json --slurpfile copy copy-reads.json --slurpfile release release-reads.json --slurpfile both both-reads.json -f "$recipes/findings.jq" grades.json > findings.json
jq --slurpfile raw "$run/results/both.json" -f "$recipes/paired-boundary.jq" grades.json > paired-boundary.json
sha256sum "$tool/grade-release" "$tokenizer" "$capture/manifest.json" "$capture/home-writer-input.json" "$run"/results/{baseline,copy,release,both}.json grades.json overview.json job-source.json findings.json paired-boundary.json ./*-reads.json > grade.sha256
