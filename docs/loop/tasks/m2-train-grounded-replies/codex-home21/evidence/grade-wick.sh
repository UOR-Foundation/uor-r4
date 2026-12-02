#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
runs=$(dirname "$run")
model="$runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
stock="$runs/20261121-codex-persistent-cursor/target/release/persistent-cursor-trace"
prior="$runs/20261121-codex-unresolved-retry/target/release/unresolved-retry-trace"
tok=/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json
capture="$run/capture"
bin="$run/independent/target/release"
mkdir "$out"
cd "$out"
printf '%s  %s\n' 7766491649581a3dd509552dfd0e5a51e482595d618a9fbf8f0d88534cdca48f "$stock" 9f9a1f737e2e88d1acfdd19446a4a83f798a674b07afc49ae5349b27a6ffdd9f "$prior" 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$model" | sha256sum -c -
"$bin/check-job-source" --entry "$tok" "$capture" "$capture/dispatch.json" "$(jq length "$capture/manifest.json")" > checked-job-spans.json
"$stock" "$model" predict "$capture/writer-input.json" > stock.json
"$prior" "$model" selective "$capture/writer-input.json" > prior-selective.json
for arm in inherited rebase; do
  "$bin/grade-release" --home-entry "$tok" "$capture" stock.json prior-selective.json "$run/results/$arm.json" "$arm-grades.json"
done
jq --slurpfile red rebase-grades.json -f "$recipes/compare.jq" inherited-grades.json > comparison.json
jq --slurpfile g rebase-grades.json --slurpfile before inherited-grades.json --slurpfile span "$capture/home-source-spans.json" -f "$recipes/trajectory.jq" "$run/results/rebase.json" > trajectory.json
sha256sum "$tok" "$model" "$stock" "$prior" "$bin/grade-release" "$bin/check-job-source" "$capture/manifest.json" "$capture/writer-input.json" "$capture/home-writer-input.json" "$run/results/inherited.json" "$run/results/rebase.json" ./*.json > run.sha256
jq -f "$recipes/insight.jq" trajectory.json > insight.json
jq --slurpfile raw "$run/results/rebase.json" --slurpfile cap "$capture/records.jsonl" -f "$recipes/source-check.jq" trajectory.json > source-check.json
sha256sum insight.json source-check.json > followup.sha256
