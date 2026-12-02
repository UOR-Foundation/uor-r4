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
tokenizer=$(awk '$2 ~ /\/tokenizer\.json$/ {print $2}' capture/frozen-inputs.sha256)
for arm in prior baseline direct; do
  for item in nothing:stop home:continue; do
    state=${item%:*}
    intent=${item#*:}
    jq --arg intent "$intent" --slurpfile gold capture/reference-final.json --slurpfile packet capture/home-writer-input.json \
      --slurpfile span capture/terminal-role-spans.json --slurpfile bounds capture/question-bounds.json \
      -f "$scorer" "results/$arm-$state.json" > "$out/base-$arm-$state.json"
    jq --arg arm "$arm" --slurpfile summary "$out/base-$arm-$state.json" --slurpfile gold capture/reference-final.json \
      --slurpfile span capture/terminal-role-spans.json --slurpfile vocab "$tokenizer" \
      -f "$recipes/trace.jq" "results/$arm-$state.json" > "$out/$arm-$state.json"
  done
  jq -se 'add|sort_by(.pair,.intent)|if length==256 and (map(.id)|unique|length)==256 and
    all(group_by(.pair)[];map(.intent)|sort==["continue","stop"]) then . else error("invalid pairing") end' \
     "$out/$arm-nothing.json" "$out/$arm-home.json" > "$out/$arm.json"
done
cmp "$out/prior.json" "$out/baseline.json"
jq --slurpfile d "$out/direct.json" '($d[0]|INDEX(.id)) as $ds|
 map(. as $b|$ds[.id] as $d|if .id!=$d.id or .pair!=$d.pair then error("unpaired") else
 {id,pair,ending,intent,wording,baseline:.passes,direct:$d.passes} end)' "$out/baseline.json" > "$out/paired.json"
jq -c '.[]' "$out/paired.json" > "$out/rows.jsonl"
jq -f "$recipes/outcomes.jq" "$out/paired.json" > "$out/outcomes.json"
jq --slurpfile m capture/manifest.json -f "$recipes/examples.jq" "$out/paired.json" > "$out/examples.json"
jq -f "$recipes/handoff.jq" "$out/paired.json" > "$out/handoff.json"
