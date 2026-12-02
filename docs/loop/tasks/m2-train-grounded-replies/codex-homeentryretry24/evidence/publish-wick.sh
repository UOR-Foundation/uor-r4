#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?completed run root}")
out=$(realpath -m "${2:?new publication directory}")
mkdir "$out"; cd "$out"
arms=(baseline entry opener both wrong_entry wrong_opener)
pairs=96
if [[ ${3:-} == independent ]]; then
    arms+=(conditional_opener conditional_both)
    pairs=48
fi
(cd "$r/measured" && sha256sum --strict --quiet -c measured.sha256)
for arm in "${arms[@]}"; do
    jq -ce --arg arm "$arm" 'select(.arm==$arm)' "$r/measured/fresh-cases.jsonl" > "fresh-$arm.jsonl"
done
jq -ce '{id,arm,first:.first.exact,returned:.returned.exact,retry,first_steps:.first.steps,returned_steps:.returned.steps}' \
    "$r/measured/regress-cases.jsonl" > regression.jsonl
jq -cs '
  def member: {id,exact:.returned.exact,first_exact:.first.exact,retry,
    decision:.returned.decision.followed_intent,first_wrong:.returned.first_wrong.offset};
  group_by(.pair)[] | . as $p | {pair:.[0].pair,horizon:.[0].horizon,wording:.[0].wording,order:.[0].order,
    arms:(group_by(.arm)|map(
      if length!=2 or (map(.completion)|sort)!=["continue","stop"] or (map(.expected_text)|unique|length)!=2
      then error("incomplete pair") else . end |
      {key:.[0].arm,value:{stop:(first(.[]|select(.completion=="stop"))|member),
        continue:(first(.[]|select(.completion=="continue"))|member),
        first_exact:all(.[];.first.exact),returned_exact:all(.[];.returned.exact)}})|from_entries)}' \
    "$r/measured/fresh-cases.jsonl" > fresh-pairs.jsonl
jq -ecs --argjson n "$pairs" --argjson a "${#arms[@]}" 'length==$n and all(.[];(.arms|keys|length)==$a)' fresh-pairs.jsonl > pair-coverage.check
jq -n --slurpfile a "$r/measured/fresh-effects.json" --slurpfile b "$r/measured/fresh-summary.json" '
  ($b[0].arms|INDEX(.arm)) as $movement |
  {fresh:[$a[0].overall[]|. + {retained_changes:$movement[.arm].returned_movement,
          preserved_baseline_exact_stops:$movement[.arm].stops_preserved}],
   by_horizon:$a[0].by_horizon,by_fact_order:$a[0].by_order,by_completion:$a[0].by_completion}' > results.json
cp "$r/smoke/archived-positive.check" "$r/raw/streams.sha256" "$r/evidence/FIT.sha256" "$r/measured/verified-records.txt" .
sha256sum *.jsonl *.json *.check *.sha256 *.txt > publication.sha256
