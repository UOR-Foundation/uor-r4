#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
prev=$(realpath "$2")
cd "$r/audit"
cp "$prev/audit/token-pieces.json" .
cp "$prev/audit/bank.json" .
for arm in native nothing home carry disabled inverted carry-stop carry-home ordinary clause; do
  cmp "$prev/writer/calibration/$arm.json" "$r/writer/calibration/$arm.json"
  printf '%s byte-identical\n' "$arm"
done > calibration-legacy.check
for arm in action-buffer global-negator bound-negator; do
  jq -e -L "$PWD" --arg arm "$arm" --slurpfile keys bank.json --slurpfile pieces token-pieces.json \
    -f calibration.jq "$r/writer/calibration/$arm.json" > "calibration-$arm.json"
done
