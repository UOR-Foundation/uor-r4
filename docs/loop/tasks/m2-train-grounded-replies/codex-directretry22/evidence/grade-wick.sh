#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
out=$(realpath -m "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
scorer="$recipes/value-score.jq"
if [[ ! -f $scorer ]]; then scorer="$recipes/../../codex-jobvalue22/evidence/score.jq"; fi
mkdir "$out"
cd "$root"
(cd results && sha256sum -c raw.sha256 inputs.sha256) > "$out/seals.txt"
for arm in prior baseline form advance both; do
  for spec in nothing:stop home:continue; do
    state=${spec%:*}
    intent=${spec#*:}
    jq --arg intent "$intent" --slurpfile gold capture/reference-final.json --slurpfile packet capture/home-writer-input.json \
      --slurpfile span capture/terminal-role-spans.json --slurpfile bounds capture/question-bounds.json \
      -f "$scorer" "results/$arm-$state.json" > "$out/base-$arm-$state.json"
    jq --slurpfile summary "$out/base-$arm-$state.json" -f "$recipes/trace.jq" "results/$arm-$state.json" > "$out/$arm-$state.json"
  done
  jq -se 'add|sort_by(.pair,.intent)|if length==256 and (map(.id)|unique|length)==256 and
    all(group_by(.pair)[];map(.intent)|sort==["continue","stop"]) then . else error("pair census") end' \
    "$out/$arm-nothing.json" "$out/$arm-home.json" > "$out/$arm.json"
done
cmp "$out/prior.json" "$out/baseline.json"
jq -s '
  (.[1]|INDEX(.id)) as $f|(.[2]|INDEX(.id)) as $a|(.[3]|INDEX(.id)) as $c|
  .[0]|map(. as $r|{id,pair,ending,intent,wording,baseline:.passes,form:$f[.id].passes,
  advance:$a[.id].passes,both:$c[.id].passes})' "$out/"{baseline,form,advance,both}.json > "$out/paired.json"
jq -f "$recipes/outcomes.jq" "$out/paired.json" > "$out/outcomes.json"
jq -c '.[]|. as $r|{id,pair,ending,intent,wording,
  policies:[("baseline","form","advance","both") as $a|$r[$a] as $ps|{arm:$a,retry:(($ps|length)>1),
    first_exact:$ps[0].exact,returned_exact:$ps[-1].exact,first_wrong:$ps[0].wrong,returned_wrong:$ps[-1].wrong,
    outstanding:[$ps[0].events[]|select(.resolution=="unresolved")|{index,form,action,slot}]}]}' \
  "$out/paired.json" > "$out/rows.jsonl"
for state in nothing home; do
  intent=stop
  if [[ $state == home ]]; then intent=continue; fi
  jq --arg intent "$intent" --slurpfile g capture/reference-final.json --slurpfile m capture/manifest.json \
    -f "$recipes/examples.jq" "results/both-$state.json" > "$out/examples-$state.json"
  jq --arg intent "$intent" --slurpfile g capture/reference-final.json \
    -f "$recipes/crossed.jq" "results/both-$state.json" > "$out/crossed-$state.json"
done
jq -s 'add' "$out"/examples-{nothing,home}.json > "$out/examples.json"
jq -s '{nothing:.[0],home:.[1]}' "$out"/crossed-{nothing,home}.json > "$out/crossed.json"
