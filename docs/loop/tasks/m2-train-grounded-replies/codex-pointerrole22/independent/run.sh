#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?run directory}")
recipes=$(cd "$(dirname "$0")" && pwd)
cd "$run"
test -s results/raw.sha256
test "$(wc -l < results/raw.sha256)" -eq 8
(cd results && sha256sum -c raw.sha256) > independent/seals.txt
(cd capture && sha256sum -c CAPTURE.sha256 && sha256sum -c QUESTION.sha256) >> independent/seals.txt
(cd results && sha256sum -c inputs.sha256) >> independent/seals.txt
for state in nothing home; do
  jq --slurpfile gold capture/reference-final.json \
     --slurpfile roles capture/terminal-role-spans.json \
     --slurpfile questions capture/question-bounds.json \
     --slurpfile writer capture/home-writer-input.json \
     --slurpfile prior "results/prior-$state.json" \
     --slurpfile block "results/block-$state.json" \
     --slurpfile assistant "results/assistant-$state.json" \
     -f "$recipes/readback.jq" "results/native-$state.json" > "independent/$state.json"
done
jq -s -f "$recipes/census.jq" independent/{nothing,home}.json > independent/census.json
jq -s -f "$recipes/witness.jq" independent/{nothing,home}.json > independent/witness.json
jq -s -f "$recipes/scope.jq" independent/{nothing,home}.json > independent/scope.json
jq -s -f "$recipes/equivalence.jq" independent/{nothing,home}.json > independent/equivalence.json
