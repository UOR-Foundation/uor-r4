#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
fields='[{"case_id":"a","prefix_sha256":"p","addresses":[[10,317,0],[11,317,1],null]},{"case_id":"b","prefix_sha256":"q","addresses":[[10,317,0],[11,317,1],null]}]'
truth='[{"case_id":"a","group_id":"g","partner_id":"b","address":[11,317,1],"article":"one"},{"case_id":"b","group_id":"g","partner_id":"a","address":null,"article":"one"}]'
raw=$(jq -nc --argjson fields "$fields" '$fields|map(. as $f|
 {case_id,arm:"test",split:"fit",group_id:"g",prefix_sha256,decision:(if .case_id=="a" then "source" else "no_source" end),
 best_index:(if .case_id=="a" then 1 else 2 end),top_ties:1,best_score:2} as $r|
 $r+{best_address:$f.addresses[$r.best_index],candidates:[$f.addresses|to_entries[]|{address:.value,score:(if .key==$r.best_index then 2 else 0 end)}]})')
run(){
 jq -en --arg arm test --arg split fit --argjson raw "$raw" --argjson truth "$truth" --argjson fields "$fields" -f "$here/source.jq"
}
run | jq -e '.paired.mixed_correct==1 and .counts.strict_no_source==1 and .paired.mixed_beat_partner==1' >/dev/null
clean=$raw
raw=$(jq -c '.[0] |= (.best_index=0 | .best_address=.candidates[0].address | .candidates[0].score=2 | .candidates[1].score=0)' <<<"$clean")
run | jq -e '.counts.same_id_wrong_address==1 and .paired.mixed_correct==0 and .rows[0].gold_rank==2' >/dev/null
raw=$(jq -c '.[1] |= (.decision="prior"|.best_index=0|.best_address=.candidates[0].address|.best_score=0|.top_ties=3|.candidates[].score=0)' <<<"$clean")
run | jq -e '.counts.tied_max==1 and .counts.prior==1 and .counts.strict_no_source==0 and .paired.mixed_correct==0' >/dev/null
raw=$(jq -c '.[0].candidates[0].address[2]=1' <<<"$clean")
if run >/dev/null 2>&1; then exit 1; fi
raw=$(jq -c '.[1].best_score=3' <<<"$clean")
if run >/dev/null 2>&1; then exit 1; fi
raw=$clean
raw=$(jq -c '.[0].candidates[0].address=[11,317,1]' <<<"$raw")
fields=$(jq -c '.[0].addresses[0]=[11,317,1]' <<<"$fields")
if run >/dev/null 2>&1; then exit 1; fi
echo 'Strict source, explicit NoSource, same-ID wrong site, abstention, forged address and score checked.'
