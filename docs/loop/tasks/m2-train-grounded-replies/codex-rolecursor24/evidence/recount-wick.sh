#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run root}"); raw=$(realpath "${2:?four-arm output root}"); out=$(realpath -m "${3:?new separate recount directory}")
script=$(realpath "$(dirname "$0")")
mkdir "$out"; cd "$out"
for setname in roles long regress; do
  for arm in baseline role cursor combined; do
    jq -ef "$script/recount.jq" --arg arm "$arm" --slurpfile raw "$raw/$setname-$arm/rows.jsonl" "$r/panel/frozen/$setname/reference.json" > "$setname-$arm.json"
  done
done
jq -es '
  def n(f):map(select(f))|length;
  map(. as $x|{arm:.[0].arm,issued:length,reached:n(.reached),exact:n(.exact),both_exact_distinct:(group_by(.pair)|n(length==2 and all(.[];.exact) and (map(.expected)|unique|length)==2)),
    first_exact:n(.initial.exact),retained_errors:(group_by(.returned.first.offset)|map({offset:.[0].returned.first.offset,count:length})),
    first_errors:(group_by(.initial.first.offset)|map({offset:.[0].initial.first.offset,count:length})),
    opening_id:n(.returned.first_id==.expected[0]),correct_full_opener:n(.returned.source.opener),source_entry:n(.returned.source.correct_entry),
    physical_through_period:n(.returned.source.physical),retries:n(.retry),first_steps:map(.initial.steps)|add,
    retry_steps:map(select(.retry)|.returned.steps)|add//0,
    role_reads:n(.inferred!=null),physical_by_role:(group_by(.role)|map({role:.[0].role,n:length,opening_id:n(.returned.first_id==.expected[0]),whole_opener:n(.returned.source.opener),physical:n(.returned.source.physical),exact:n(.exact)})),
    pairs_open_distinct:(group_by(.pair)|n(length==2 and all(.[];.returned.first_id==.expected[0]) and (map(.expected[0])|unique|length)==2))})' \
    roles-{baseline,role,cursor,combined}.json > roles-summary.json
for setname in long regress; do
  jq -es 'def n(f):map(select(f))|length; map({arm:.[0].arm,issued:length,exact:n(.exact),first_exact:n(.initial.exact),open:n(.returned.first_id==.expected[0]),full_open:n(.returned.source.opener),entry:n(.returned.source.correct_entry),physical:n(.returned.source.physical),retries:n(.retry),first_steps:map(.initial.steps)|add,retry_steps:map(select(.retry)|.returned.steps)|add//0,first_errors:(group_by(.initial.first.offset)|map({at:.[0].initial.first.offset,n:length})),retained_errors:(group_by(.returned.first.offset)|map({at:.[0].returned.first.offset,n:length})),terminal:(group_by(.stop)|map({stop:.[0].stop,n:length}))})' "$setname"-{baseline,role,cursor,combined}.json > "$setname-summary.json"
done
sha256sum *.json > recount.sha256
