#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
scorer="$recipes/value-score.jq"
if [[ ! -f $scorer ]]; then scorer="$recipes/../../codex-jobvalue22/evidence/score.jq"; fi
mkdir "$out"
cd "$root"
(cd results && sha256sum -c inputs.sha256 raw.sha256) > "$out/seals.txt"
for arm in prior baseline entry advance both wrong stale; do
  for state in nothing home; do
    intent=stop
    if [[ $state == home ]]; then intent=continue; fi
    jq --arg intent "$intent" --slurpfile gold capture/reference-final.json --slurpfile packet capture/home-writer-input.json \
      --slurpfile span capture/terminal-role-spans.json --slurpfile bounds capture/question-bounds.json \
      -f "$scorer" "results/$arm-$state.json" > "$out/base-$arm-$state.json"
    jq --arg arm "$arm" --slurpfile b "$out/base-$arm-$state.json" \
      -f "$recipes/receipt.jq" "results/$arm-$state.json" > "$out/$arm-$state.json"
  done
  jq -se 'add|sort_by(.pair,.intent)|if length==384 and (map(.id)|unique|length)==384 and
      all(group_by(.pair)[];map(.intent)|sort==["continue","stop"]) then . else error("missing pair, row or intent") end' \
    "$out/$arm-nothing.json" "$out/$arm-home.json" > "$out/$arm.json"
done
jq -s 'add|group_by(.id)|map(if length==7 then {id:.[0].id,pair:.[0].pair,intent:.[0].intent,
  ending:.[0].ending,arms:map({key:.arm,value:{retry,passes}})|from_entries} else error("arm census") end)' \
  "$out"/{prior,baseline,entry,advance,both,wrong,stale}.json > "$out/paired.json"
jq -f "$recipes/outcomes.jq" "$out/paired.json" > "$out/outcomes.json"
jq -c '.[]|.arms |= with_entries(.value|={retry:.retry,first:.passes[0].error,returned:.passes[-1].error,
  first_exact:.passes[0].exact,returned_exact:.passes[-1].exact,unresolved:.passes[0].unresolved})' \
  "$out/paired.json" > "$out/rows.jsonl"
jq -f "$recipes/check-arms.jq" "$out/paired.json" > "$out/controls.json"
tokenizer=$(awk '$2 ~ /\/tokenizer\.json$/ {print $2}' capture/frozen-inputs.sha256)
jq --slurpfile vocab "$tokenizer" --slurpfile manifest capture/manifest.json \
  -f "$recipes/examples.jq" "$out/paired.json" > "$out/examples.json"
