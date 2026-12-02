#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
value_scorer="$recipes/value-score.jq"
if [[ ! -f $value_scorer ]]; then value_scorer="$recipes/../../codex-jobvalue22/evidence/score.jq"; fi
mkdir "$out"
cd "$run"
(cd results && sha256sum -c inputs.sha256 && sha256sum -c raw.sha256) > "$out/seals.txt"
for arm in native advance; do
  for state in nothing home; do
    intent=stop
    if [[ $state == home ]]; then intent=continue; fi
    jq --arg intent "$intent" --slurpfile gold capture/reference-final.json --slurpfile packet capture/home-writer-input.json \
      --slurpfile span capture/terminal-role-spans.json --slurpfile bounds capture/question-bounds.json \
      -f "$value_scorer" "results/$arm-$state.json" > "$out/base-$arm-$state.json"
    jq --slurpfile base "$out/base-$arm-$state.json" --slurpfile gold capture/reference-final.json \
       -f "$recipes/trace.jq" "results/$arm-$state.json" > "$out/$arm-$state.json"
  done
  jq -se 'add|sort_by(.pair,.intent)|if length==384 and (map(.id)|unique|length)==384 and
     all(group_by(.pair)[];map(.intent)|sort==["continue","stop"]) then . else error("incomplete pairs") end' \
     "$out/$arm-nothing.json" "$out/$arm-home.json" > "$out/$arm.json"
done
jq --slurpfile b "$out/advance.json" '($b[0]|INDEX(.id)) as $m|map({id,pair,ending,intent,wording,prompt_length,native:.passes,advance:$m[.id].passes})' \
   "$out/native.json" > "$out/paired.json"
jq -c '.[]' "$out/paired.json" > "$out/paired.jsonl"
jq -f "$recipes/outcomes.jq" "$out/paired.json" > "$out/outcomes.json"
jq -f "$recipes/chain.jq" "$out/paired.json" > "$out/chain.json"
jq -f "$recipes/moves.jq" "$out/paired.json" > "$out/moves.json"
