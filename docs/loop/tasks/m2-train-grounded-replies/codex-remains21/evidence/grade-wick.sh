#!/usr/bin/env bash
set -euo pipefail
# Pass a new output directory. INPUT contains the untouched predictions.json.
capture=$(realpath "$1")
input=$(realpath "$2")
out=$(realpath -m "$3")
independent=$(realpath "$4")
recipes=$(cd "$(dirname "$0")" && pwd)
tokenizer=/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json
runs=/mnt/plexpool/uor-r4-corpus/runs
model="$runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
stock="$runs/20261121-codex-persistent-cursor/target/release/persistent-cursor-trace"
mkdir "$out"
cd "$out"
printf '%s  %s\n' 7766491649581a3dd509552dfd0e5a51e482595d618a9fbf8f0d88534cdca48f "$stock" | sha256sum -c -
"$independent/check-job-source" --entry "$tokenizer" "$capture" "$capture/dispatch.json" "$(jq length "$capture/manifest.json")" > checked-spans.json
"$stock" "$model" predict "$capture/writer-input.json" > stock.json
"$independent/grade-release" --remaining "$tokenizer" "$capture" stock.json "$input" grades.json
jq -f "$recipes/summarize.jq" grades.json > summary.json
jq --slurpfile grades grades.json -f "$recipes/decisions.jq" "$input" > decisions.json
jq -f "$recipes/lookup-summary.jq" decisions.json > lookup-summary.json
jq --slurpfile grades grades.json -f "$recipes/pass-summary.jq" "$input" > pass-summary.json
jq -c '.[]' "$input" | jq -c --arg mode pack -f "$recipes/trace-format.jq" > steps.jsonl
jq -cS --arg mode unpack -f "$recipes/trace-format.jq" steps.jsonl | sha256sum > expanded.sha256
jq -cS '.[]' "$input" | sha256sum | cmp - expanded.sha256
sha256sum "$model" "$tokenizer" "$stock" "$input" "$capture/writer-input.json" "$capture/manifest.json" "$independent/grade-release" "$independent/check-job-source" stock.json grades.json summary.json decisions.json lookup-summary.json steps.jsonl > run.sha256
