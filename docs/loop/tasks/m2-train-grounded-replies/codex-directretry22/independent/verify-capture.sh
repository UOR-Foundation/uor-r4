#!/usr/bin/env bash
set -euo pipefail

capture=$(realpath "${1:?capture directory}")
audit=$(realpath "${2:?audit directory}")
recipes=$(cd "$(dirname "$0")" && pwd)
test ! -e "$audit/capture-independent.json"
cd "$capture"
sha256sum -c STOCK.sha256 CAPTURE.sha256 QUESTION.sha256 PRESEAL.sha256 > "$audit/capture-independent.check"
sha256sum -c frozen-inputs.sha256 >> "$audit/capture-independent.check"
tokenizer=$(awk '$2 ~ /\/tokenizer\.json$/ {print $2}' frozen-inputs.sha256)
test -n "$tokenizer"
jq -se --argjson rows 256 --argjson endings '["now","present"]' \
  --slurpfile packet home-writer-input.json --slurpfile manifest manifest.json \
  --slurpfile gold reference-final.json --slurpfile spans terminal-role-spans.json \
  --slurpfile vocab "$tokenizer" -f "$recipes/capture.jq" records.jsonl > "$audit/capture-independent.json"
