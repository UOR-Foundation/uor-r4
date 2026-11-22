#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"
cd "$run/results"
sha256sum -c raw.sha256 > "$out/raw-checked.txt"
jq -s -f "$recipes/addresses.jq" "$run/capture/records.jsonl" > "$out/addresses.json"
for state in nothing home; do
  jq --slurpfile same "prior-same-$state.json" --slurpfile swap "prior-swap-$state.json" \
     --slurpfile next "next-$state.json" -f "$recipes/compare.jq" "native-$state.json" > "$out/parity-$state.json"
done
for arm in native next; do
  for state in nothing home; do
    intent=stop
    if [ "$state" = home ]; then intent=continue; fi
    jq --arg intent "$intent" --slurpfile gold "$run/audit/reference-final.json" \
       --slurpfile input "$run/capture/home-writer-input.json" --slurpfile homes "$run/capture/home-source-spans.json" \
       --slurpfile addresses "$out/addresses.json" -f "$recipes/grade.jq" "$arm-$state.json" > "$out/$arm-$intent.json"
  done
  jq -se 'add | sort_by(.pair,.intent) |
    if length==128 and (group_by(.pair)|length)==64 and all(group_by(.pair)[];map(.intent)|sort==["continue","stop"])
    then . else error("incomplete panel") end' \
    "$out/$arm-stop.json" "$out/$arm-continue.json" > "$out/$arm.json"
  jq -f "$recipes/summary.jq" "$out/$arm.json" > "$out/$arm-summary.json"
done
