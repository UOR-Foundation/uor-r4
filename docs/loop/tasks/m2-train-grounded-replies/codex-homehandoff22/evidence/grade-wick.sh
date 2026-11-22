#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
prev=$(realpath "$2") # previous task's grading recipes
out=$(realpath -m "$3")
recipes=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"
cd "$run/results"
sha256sum -c raw.sha256 > "$out/raw-checked.txt"
jq -s -f "$prev/addresses.jq" "$run/capture/records.jsonl" > "$out/addresses.json"
for state in nothing home; do
  jq --slurpfile prev "prior-$state.json" -f "$recipes/check-parity.jq" "baseline-$state.json" > "$out/parity-$state.json"
  jq --slurpfile rivals "$run/capture/home-rivals.json" --slurpfile baseline "baseline-$state.json" --slurpfile wrong "wrong-$state.json" -f "$recipes/control.jq" "handoff-$state.json" > "$out/control-$state.json"
done
for arm in baseline handoff wrong; do
  for state in nothing home; do
    intent=stop
    if [[ $state == home ]]; then intent=continue; fi
    raw="$arm-$state.json"
    jq --arg intent "$intent" --slurpfile gold "$run/audit/reference-final.json" \
       --slurpfile input "$run/capture/home-writer-input.json" --slurpfile homes "$run/capture/home-source-spans.json" \
       --slurpfile addresses "$out/addresses.json" -f "$prev/grade.jq" "$raw" |
       jq --slurpfile raw "$raw" -f "$recipes/grading.jq" > "$out/$arm-$intent.json"
  done
  jq -se 'add | sort_by(.pair,.intent) |
    if length==128 and (map(.id)|unique|length)==128 and (group_by(.pair)|length)==64 and all(group_by(.pair)[];map(.intent)|sort==["continue","stop"])
    then . else error("incomplete panel") end' "$out/$arm-stop.json" "$out/$arm-continue.json" > "$out/$arm.json"
  jq -f "$prev/summary.jq" "$out/$arm.json" > "$out/$arm-summary.json"
done
jq --slurpfile handoff "$out/handoff.json" --slurpfile wrong "$out/wrong.json" -f "$recipes/paired.jq" "$out/baseline.json" > "$out/paired.json"
