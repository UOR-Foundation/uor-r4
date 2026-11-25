#!/usr/bin/env bash
set -euo pipefail
grade=$(cd "$(dirname "$0")" && pwd -P)
ref=$(realpath "${1:?reference.json}")
raw=$(realpath "${2:?writer output directory}")
out=$(realpath -m "${3:?new grade directory}")
tokenizer=/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json
jq '.model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries' "$tokenizer" |
  jq -e '."1" and ."16" and ."2997"' >/dev/null
mkdir "$out"
names=(native entry eos both decoy native-stop entry-stop eos-stop both-stop decoy-stop)
for name in "${names[@]}"; do
    jq -ec --arg name "$name" '[$name,.]' "$raw/$name.json"
done | jq -s . > "$out/arms.json"
jq -e --argjson calibration false --slurpfile vocab <(jq '.model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries' "$tokenizer") \
    --slurpfile arms "$out/arms.json" -f "$grade/score.jq" "$ref" > "$out/rows.json"
jq -e -f "$grade/summary.jq" "$out/rows.json" > "$out/summary.json"
sha256sum "$ref" "$tokenizer" "$grade"/{score,summary}.jq > "$out/inputs.sha256"
(cd "$out" && sha256sum arms.json rows.json summary.json inputs.sha256 > SCORES.sha256)
