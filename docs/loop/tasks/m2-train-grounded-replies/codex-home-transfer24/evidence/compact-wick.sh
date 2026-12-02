#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")"); r=$(realpath "${1:?root}"); out=$(realpath -m "${2:?new compact output}")
mkdir "$out"; cd "$out"
jq -ef "$recipe/agreement.jq" --slurpfile rec "$r/recount/rows.json" "$r/grades/primary/rows.json" > agreement.rows
jq -e '{rows:length,mismatches:map(select(.independent!=.graded))|length} | select(.rows==320 and .mismatches==0)' agreement.rows > grade-agreement.json
cp "$r/recount/summary.json" fourth-summary.json
jq -c '.[]' "$r/recount/rows.json" > fourth-rows.jsonl
for section in roles regress long; do
  cp "$r/ordinary/grades/$section.summary.json" "ordinary-$section.json"
  cp "$r/ordinary/loci/$section.passes.json" "ordinary-$section-passes.json"
  jq -c '.[] | {id,role,pair,order,swapped,wording,movement,same_history,stock:(.stock|{first,exact,stop}),candidate:(.candidate|{first,exact,stop})}' "$r/ordinary/grades/$section.rows.json" > "ordinary-$section-per-case.jsonl"
done
cp "$r/ordinary/loci/"{long-summary,openings-summary}.json .
jq -c '.[]|{id,job,job_start,old_id:.stock.token,old_source:.stock.address,new_id:.candidate.token,new_source:.candidate.address,
 value_entry:.entry.address,next_value_address:.next.address,wrong:.wrong,source_at_first_wrong:.at_wrong.address}' "$r/ordinary/traces/long.addresses.json" > ordinary-long-addresses.jsonl
jq -n --slurpfile w "$r/grades/primary/rows.json" '
 first($w[0][]|select(.release_action=="home" and .original_sources.home.value=="black ash hollow")) as $row |
 {id:$row.id,pair:$row.pair,role:$row.release_action,job:$row.original_sources.job,home:$row.original_sources.home,
  samples:[$row.arms|to_entries[]|{arm:.key,first:.value.returned.first_wrong_token,
    fourth_entry:.value.returned.fourth_home.value_entry,fourth_period:.value.returned.fourth_home.period,
    end:.value.returned.eos.observed_at_expected}]}' > worked-fourth.json
cp "$r/grade/FIT."{utc,sha256} .
cp "$r/ordinary/reader/build/executable.sha256" ordinary-client.sha256
cp "$r/ordinary/panel/freeze.utc" ordinary-freeze.utc
(cd "$r/ordinary/panel" && sha256sum freeze.sha256 long/long.sha256) > ordinary-freeze.sha256
sha256sum *.json *.jsonl *.utc FIT.sha256 ordinary-client.sha256 ordinary-freeze.sha256 > compact.sha256
