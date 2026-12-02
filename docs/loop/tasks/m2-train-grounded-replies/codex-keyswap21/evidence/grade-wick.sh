#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
gold=$(realpath "$2")
out=$(realpath -m "$3")
recipes=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"
cd "$run/results"
sha256sum -c raw.sha256 > "$out/seal-check.txt"
jq -s -f "$recipes/assistant.jq" "$run/capture/records.jsonl" > "$out/assistant-addresses.json"
for arm in native same swap; do
  for state in nothing home; do
    intent=stop
    if [ "$state" = home ]; then intent=continue; fi
    jq -e -f "$recipes/history.jq" "$arm-$state.json" > "$out/$arm-$state-physical-keys.txt"
    jq --arg mode "$arm" --arg intent "$intent" --slurpfile gold "$gold" \
       --slurpfile input "$run/capture/home-writer-input.json" \
       --slurpfile frozen "frozen-$state.json" --slurpfile addresses "$out/assistant-addresses.json" \
       -f "$recipes/score.jq" "$arm-$state.json" > "$out/$arm-$intent.json"
  done
  jq -se 'add | sort_by(.pair,.intent) |
    if length==128 and (group_by(.pair)|length)==64 and
       all(group_by(.pair)[];map(.intent)|sort==["continue","stop"]) then .
    else error("not 64 matched stop/continue pairs") end' \
    "$out/$arm-stop.json" "$out/$arm-continue.json" > "$out/$arm.json"
  jq -f "$recipes/summary.jq" "$out/$arm.json" > "$out/$arm-summary.json"
done
cmp "$out/native.json" "$out/same.json"
