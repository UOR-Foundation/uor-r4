#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"
cd "$run"
(cd results && sha256sum -c raw.sha256 && sha256sum -c inputs.sha256) > "$out/seal.check"
count=$(jq length capture/reference-final.json)
for state in nothing home; do
  jq --slurpfile prev "results/prior-$state.json" --argjson count "$count" -f "$recipes/parity.jq" "results/native-$state.json" > "$out/parity-$state.json"
  jq --slurpfile base "results/native-$state.json" -f "$recipes/order-check.jq" "results/reversed-$state.json" > "$out/order-$state.json"
done
for arm in native reversed; do
  for state in nothing home; do
    intent=stop
    if [[ $state == home ]]; then intent=continue; fi
    jq --arg intent "$intent" --slurpfile input capture/home-writer-input.json --slurpfile homes capture/home-source-spans.json \
      --slurpfile gold capture/reference-final.json -f "$recipes/grade.jq" "results/$arm-$state.json" > "$out/$arm-$intent.json"
  done
  jq -se --argjson n "$count" 'add|sort_by(.pair,.intent)|if length==$n and (map(.id)|unique|length)==$n and
    all(group_by(.pair)[];map(.intent)|sort==["continue","stop"]) then . else error("unbalanced pair count") end' \
    "$out/$arm-stop.json" "$out/$arm-continue.json" > "$out/$arm.json"
done
jq --slurpfile reversed "$out/reversed.json" -f "$recipes/paired.jq" "$out/native.json" > "$out/paired.json"
jq -f "$recipes/summary.jq" "$out/paired.json" > "$out/summary.json"
