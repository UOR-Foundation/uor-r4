#!/usr/bin/env bash
set -euo pipefail
# OUT is a new directory. All model executions take place on Wick.
capture=$(realpath "$1")
blanket=$(realpath "$2")
selective=$(realpath "$3")
out=$(realpath -m "$4")
bin=$(realpath "$5")
recipes=$(cd "$(dirname "$0")" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
tokenizer=/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json
model="$runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
stock="$runs/20261121-codex-persistent-cursor/target/release/persistent-cursor-trace"
mkdir "$out"
cd "$out"
printf '%s  %s\n' 7766491649581a3dd509552dfd0e5a51e482595d618a9fbf8f0d88534cdca48f "$stock" | sha256sum -c -
"$bin/check-job-source" --entry "$tokenizer" "$capture" "$capture/dispatch.json" "$(jq length "$capture/manifest.json")" > checked-spans.json
"$stock" "$model" predict "$capture/writer-input.json" > stock.json
"$bin/grade-release" --remaining "$tokenizer" "$capture" stock.json "$blanket" blanket-grades.json
"$bin/grade-release" --retry "$tokenizer" "$capture" stock.json "$blanket" "$selective" selective-grades.json
jq --slurpfile sel selective-grades.json -f "$recipes/compare.jq" blanket-grades.json > comparison.json
jq --slurpfile g blanket-grades.json --slurpfile sel "$selective" -f "$recipes/disposition.jq" "$blanket" > disposition.json
sha256sum "$model" "$tokenizer" "$capture/manifest.json" "$capture/writer-input.json" "$blanket" "$selective" "$bin/grade-release" "$bin/check-job-source" stock.json blanket-grades.json selective-grades.json comparison.json > run.sha256
jq --slurpfile s selective-grades.json -f "$recipes/first-errors.jq" blanket-grades.json > first-errors.json
jq --slurpfile g selective-grades.json --slurpfile records "$capture/records.jsonl" -f "$recipes/continuation.jq" "$selective" > continuation.json
