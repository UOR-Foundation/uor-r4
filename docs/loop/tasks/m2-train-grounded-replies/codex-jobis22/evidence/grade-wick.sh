#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"
cd "$run"
(cd results && sha256sum -c inputs.sha256 && sha256sum -c raw.sha256) > "$out/seals.txt"
for arm in native successor literal; do
  for state in nothing home; do
    intent=stop
    if [[ $state == home ]]; then intent=continue; fi
    jq --arg intent "$intent" --slurpfile gold capture/reference-final.json --slurpfile input capture/home-writer-input.json \
      --slurpfile span capture/terminal-role-spans.json --slurpfile home capture/home-source-spans.json \
      -f "$recipes/score.jq" "results/$arm-$state.json" > "$out/$arm-$state.json"
  done
  jq -se 'add|sort_by(.pair,.intent)|if length==384 and (map(.id)|unique|length)==384 and
    all(group_by(.pair)[];map(.intent)|sort==["continue","stop"])
    then . else error("unbalanced pair census") end' "$out/$arm-nothing.json" "$out/$arm-home.json" > "$out/$arm.json"
done
jq -n --slurpfile native "$out/native.json" --slurpfile succ "$out/successor.json" --slurpfile lit "$out/literal.json" '
 ($succ[0]|INDEX(.id)) as $s|($lit[0]|INDEX(.id)) as $l|
 $native[0]|map(. as $n|{id,pair,intent,ending,wording,prompt_length,value_pair,native:.passes,successor:$s[.id].passes,literal:$l[.id].passes})' > "$out/paired.json"
jq -c '.[]' "$out/paired.json" > "$out/paired.jsonl"
jq -f "$recipes/outcomes.jq" "$out/paired.json" > "$out/outcomes.json"
jq -f "$recipes/moves.jq" "$out/paired.json" > "$out/moves.json"
jq -f "$recipes/witnesses.jq" "$out/paired.json" > "$out/witnesses.json"
jq -f "$recipes/address-counts.jq" "$out/paired.json" > "$out/address-counts.json"
