#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"
cd "$run"
(cd results && sha256sum -c inputs.sha256 && sha256sum -c raw.sha256) > "$out/checksums.txt"
n=$(jq length capture/reference-final.json)
for state in nothing home; do
  jq --slurpfile prev "results/prior-$state.json" --argjson count "$n" -f "$recipes/parity.jq" "results/native-$state.json" > "$out/parity-$state.json"
  for target in block assistant; do
    jq --slurpfile base "results/native-$state.json" --slurpfile questions capture/question-bounds.json --slurpfile spans capture/terminal-role-spans.json \
      -f "$recipes/intervention.jq" "results/$target-$state.json" > "$out/control-$target-$state.json"
  done
done
for arm in native block assistant; do
  for state in nothing home; do
    intent=stop
    if [[ $state == home ]]; then intent=continue; fi
    jq --arg intent "$intent" --slurpfile input capture/home-writer-input.json --slurpfile spans capture/terminal-role-spans.json \
       --slurpfile homes capture/home-source-spans.json --slurpfile gold capture/reference-final.json \
       -f "$recipes/grade.jq" "results/$arm-$state.json" > "$out/$arm-$intent.json"
  done
  jq -se --argjson n "$n" 'add | sort_by(.pair,.intent) | if length==$n and (map(.id)|unique|length)==$n and
    all(group_by(.pair)[];map(.intent)|sort==["continue","stop"]) then . else error("unbalanced pairs") end' \
     "$out/$arm-stop.json" "$out/$arm-continue.json" > "$out/$arm.json"
done
jq --slurpfile block "$out/block.json" --slurpfile assistant "$out/assistant.json" -f "$recipes/paired.jq" "$out/native.json" > "$out/paired.json"
jq -c '.[]' "$out/paired.json" > "$out/paired.jsonl"
jq -f "$recipes/outcomes.jq" "$out/paired.json" > "$out/outcomes.json"
