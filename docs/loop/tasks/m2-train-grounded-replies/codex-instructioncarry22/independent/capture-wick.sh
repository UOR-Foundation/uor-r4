#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
audit="$r/audit"
c="$r/capture"
artifact=${2:?expected stock artifact digest}
cd "$c"
sha256sum -c CAPTURE-IDENTITIES.sha256 STOCK.sha256 > "$audit/capture-identity.check"
jq -es 'map(. as $record | ($record.transcript|fromjson)+{id:$record.id,script:($record.script|fromjson)})' records.jsonl > "$audit/stock-index.json"
jq -e --arg artifact "$artifact" --slurpfile strict home-writer-input.json --slurpfile manifest manifest.json \
  -f "$audit/stock.jq" "$audit/stock-index.json" > "$audit/stock-checked.json"
jq -e --slurpfile refs reference-final.json --slurpfile bounds question-bounds.json \
  --slurpfile spans terminal-role-spans.json --slurpfile diffs user-intent-diff.json \
  --slurpfile stock "$audit/stock-index.json" -f "$audit/capture.jq" home-writer-input.json > "$audit/independent-capture.json"
