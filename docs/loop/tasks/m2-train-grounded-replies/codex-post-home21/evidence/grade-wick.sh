#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
old="$(dirname "$run")/20261121-codex-home-release-factorial"
tokenizer=/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json
tool="$run/independent/target/release"
policies=(baseline empty-neutral eos-nothing job-nothing eos-neutral job-neutral both-neutral both-neutral-reversed)
mkdir "$out"
cd "$out"
"$tool/check-job-source" --entry "$tokenizer" "$run/capture" "$run/capture/dispatch.json" 128 > job-source.json
"$tool/grade-release" --post-home-rows "$tokenizer" "$run/capture" "$run/results" grades.json
jq -f "$recipes/outcomes.jq" grades.json > outcomes.json
jq --slurpfile manifest "$old/capture/manifest.json" -f "$recipes/addresses.jq" "$old/results/both.json" > historical-signatures.json
jq --slurpfile manifest "$run/capture/manifest.json" -f "$recipes/addresses.jq" "$run/results/baseline.json" > fresh-signatures.json
jq --slurpfile cal historical-signatures.json -f "$recipes/transfer.jq" fresh-signatures.json > transfer.json
jq --slurpfile diff "$run/capture/user-intent-diff.json" -f "$recipes/pairs.jq" fresh-signatures.json > paired-state.json
jq -f "$recipes/state-overview.jq" paired-state.json > state-overview.json
for p in "${policies[@]}"; do
  jq --arg policy "$p" --slurpfile grades grades.json -f "$recipes/emit.jq" "$run/results/$p.json" > "$p-reads.json"
done
sha256sum "$tool/grade-release" "$tokenizer" "$run/capture/manifest.json" "$run/capture/home-writer-input.json" "$old/results/both.json" ./*.json > grade.sha256
