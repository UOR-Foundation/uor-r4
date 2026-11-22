#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
p=$(realpath "$2")
candidate=$(realpath "$3")
artifact=$(realpath "$4")
audit="$r/audit"
c="$p/capture"
cal=${5:-history}
cd "$audit"
mkdir "$cal"
sha256sum "$candidate" "$artifact" "$c/home-writer-input.json" > "$cal/inputs.sha256"
for arm in nothing home native carry disabled inverted carry-stop carry-home; do
  "$candidate" "$artifact" "$arm" both "$c/home-writer-input.json" > "$cal/$arm.raw.json" 2> "$cal/$arm.stderr"
  test ! -s "$cal/$arm.stderr"
  jq -e --arg arm "$arm" --slurpfile refs "$c/reference-final.json" \
    --slurpfile strict "$c/home-writer-input.json" --slurpfile frozen "$p/results/nothing.json" \
    -f score.jq "$cal/$arm.raw.json" > "$cal/$arm.json"
  jq -e -f outcomes.jq "$cal/$arm.json" > "$cal/$arm.summary.json"
done
for arm in nothing home native; do cmp "$cal/$arm.raw.json" "$p/results/$arm.json"; done
jq -es 'map(. as $record | ($record.transcript|fromjson)+{id:$record.id,script:($record.script|fromjson)})' \
  "$c/records.jsonl" > "$cal/stock-index.json"
jq -e --arg artifact "$(sha256sum "$artifact"|cut -d" " -f1)" --slurpfile strict "$c/home-writer-input.json" \
  --slurpfile manifest "$c/manifest.json" -f stock.jq "$cal/stock-index.json" > "$cal/stock-checked.json"
jq -n --slurpfile stop "$cal/carry-stop.json" --slurpfile home "$cal/carry-home.json" \
  --slurpfile carry "$cal/carry.json" --slurpfile off "$cal/disabled.json" --slurpfile invert "$cal/inverted.json" \
  --slurpfile stock "$cal/stock-checked.json" --slurpfile strict "$c/home-writer-input.json" \
  --slurpfile diffs "$c/user-intent-diff.json" --slurpfile keys bank-check.json \
  -f treatments.jq > "$cal/treatments.json"
sha256sum "$cal"/*.json > "$cal/calibration.sha256"
