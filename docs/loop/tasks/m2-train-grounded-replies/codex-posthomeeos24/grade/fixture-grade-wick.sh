#!/usr/bin/env bash
set -euo pipefail
g=$(cd "$(dirname "$0")" && pwd)
r=$(dirname "$g")
past="$(dirname "$r")/20261124-codex-stmtrelease"
a="$g/candidate-audit"
f="$r/writer/finite-pilot"
out=$(realpath -m "${1:?fresh grader fixture directory}")
mkdir "$out"
jq -en --slurpfile b "$f/blind.json" --slurpfile s "$f/spans.json" '
  $b[0].rows[0].prompt as $tape | $s[0].rows[0] as $spans |
  def span($r): $spans[$r] as $x | {start:$x[0],period:$x[1],ids:$tape[$x[0]:$x[1]],punctuation:".",punctuation_token:16};
  def words($r): $spans[$r] as $x | $tape[$x[0]:$x[1]+1];
  def copy($r): $spans[$r] as $x | [null,null,null]+[range($x[0];$x[1]+1)];
  ([2997,1541,435]+words("job")) as $j | ([617,2097,315]+words("home")) as $h |
  {rows:[["stop","job"][] as $state | {id:$state,pair:"finite-pair",prompt:$tape,reached:true,pending:$state,
   first_period:(($j|length)-1),home_period:(($j+$h|length)-1),
   third_period:(if $state=="job" then (($j+$h+$j|length)-1) else null end),
   sources:{job:span("job"),home:span("home"),third:span("job")},stock_reply:[],stock_stop:"reader_exhausted",
   expected:($j+$h+(if $state=="job" then $j else [] end)+[1]),
   copy:(copy("job")+copy("home")+(if $state=="job" then copy("job") else [] end)+[null])}]}' > "$out/reference.json"
jq '{rows:[.rows[]|{id,prompt}]}' "$out/reference.json" > "$out/blind.json"
jq '{rows:[.rows[]|{id,job:[.sources.job.start,.sources.job.period],home:[.sources.home.start,.sources.home.period]}]}' \
  "$out/reference.json" > "$out/spans.json"
jq '{rows:[.rows[]|{id,pending:"home"}]}' "$out/reference.json" > "$out/first-home.json"
jq '{rows:[.rows[]|{id,pending}]}' "$out/reference.json" > "$out/pending.json"
jq '.rows|=map(.pending=if .pending=="stop" then "job" else "stop" end)' "$out/pending.json" > "$out/pending-swapped.json"
for lane in predecessor native; do
  jq '{rows:[.rows[0]|(.id="stop"),(.id="job")]}' "$a/$lane.json" > "$out/$lane.json"
done
for lane in correct swapped; do
  first=stop
  second=third
  if [[ $lane == swapped ]]; then first=third; second=stop; fi
  jq -s '{rows:[(.[0].rows[0]|.id="stop"),(.[1].rows[0]|.id="job")]}' "$a/$first.json" "$a/$second.json" > "$out/$lane.json"
done
jq -e -L "$g" --slurpfile vocab "$g/finite/vocab.json" --slurpfile donor "$past/release/donors.json" \
  --slurpfile blind "$out/blind.json" --slurpfile spans "$out/spans.json" --slurpfile first "$out/first-home.json" \
  --slurpfile pending "$out/pending.json" --slurpfile swapped "$out/pending-swapped.json" \
  --slurpfile previous "$out/predecessor.json" --slurpfile native "$out/native.json" \
  --slurpfile correct "$out/correct.json" --slurpfile control "$out/swapped.json" \
  -f "$g/grade.jq" "$out/reference.json" > "$out/rows.json"
jq -e -f "$g/summary.jq" "$out/rows.json" > "$out/summary.json"
jq -e '.planned_pairs==1 and .planned_rows==2 and .arms[2].overall.returned.physical_exact==1
 and .arms[2].overall.first.physical_exact==0 and .arms[2].pairs[1].both_exact==0
 and (.arms[3].directions[]|select(.pending=="job")|.counts.returned.early_eos)==1' "$out/summary.json" > "$out/pipeline.check"
(cd "$out" && sha256sum *.json pipeline.check > PIPELINE-AUDIT.sha256)
