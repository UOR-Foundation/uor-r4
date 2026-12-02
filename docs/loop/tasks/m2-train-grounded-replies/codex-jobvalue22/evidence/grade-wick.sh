#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"
cd "$run"
(cd results && sha256sum -c inputs.sha256 && sha256sum -c raw.sha256) > "$out/seals.txt"
for arm in native assistant user; do
  for state in nothing home; do
    intent=stop
    if [[ $state == home ]]; then intent=continue; fi
    jq --arg intent "$intent" --slurpfile gold capture/reference-final.json --slurpfile packet capture/home-writer-input.json \
      --slurpfile span capture/terminal-role-spans.json --slurpfile bounds capture/question-bounds.json \
      -f "$recipes/score.jq" "results/$arm-$state.json" > "$out/$arm-$state.json"
  done
  jq -se 'add|sort_by(.pair,.intent)|if length==384 and (map(.id)|unique|length)==384 and
    all(group_by(.pair)[];map(.intent)|sort==["continue","stop"]) then . else error("unbalanced pairs") end' \
    "$out/$arm-nothing.json" "$out/$arm-home.json" > "$out/$arm.json"
done
jq -n --slurpfile native "$out/native.json" --slurpfile assistant "$out/assistant.json" --slurpfile user "$out/user.json" '
 ($assistant[0]|INDEX(.id)) as $a|($user[0]|INDEX(.id)) as $u|
 $native[0]|map({id,pair,intent,ending,wording,prompt_length,native:.passes,assistant:$a[.id].passes,user:$u[.id].passes})' > "$out/paired.json"
jq -c '.[]' "$out/paired.json" > "$out/paired.jsonl"
jq -f "$recipes/summary.jq" "$out/paired.json" > "$out/summary.json"
jq -f "$recipes/comparison.jq" "$out/paired.json" > "$out/comparison.json"
jq -f "$recipes/retries.jq" "$out/paired.json" > "$out/retries.json"
for state in nothing home; do
  intent=stop
  if [[ $state == home ]]; then intent=continue; fi
  jq --arg intent "$intent" --slurpfile gold capture/reference-final.json --slurpfile users "results/user-$state.json" \
    -f "$recipes/source-swap.jq" "results/assistant-$state.json" > "$out/source-swap-$state.json"
done
