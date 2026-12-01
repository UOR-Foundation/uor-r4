#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 1 ]] || { echo 'usage: finite.sh FRESH_OUTPUT_DIR' >&2; exit 64; }
src=$(cd "$(dirname "$0")" && pwd)
mkdir "$1"
cd "$1"
# Both occurrences carry ID 7. Only the question changes which occurrence is correct.
jq -nc '["a","b"]|to_entries[] | .key as $i | {case_id:.value,prefix:[0,7,9,7,(34+$i),201],
 prefix_u16le_sha256:((if $i==0 then "a" else "b" end)*64),component:"c",passage_sha256:("f"*64),
 candidates:[{absolute:1,id:7,role:"user"},{absolute:2,id:9,role:"user"},
 {absolute:3,id:7,role:"user"},{absolute:4,id:(34+$i),role:"user"}]}' > inputs.jsonl
jq -c '. as $x | (if .case_id=="a" then 1 else 3 end) as $s |
 {case_id,prefix_u16le_sha256,source:{copy_tokens:{start:$s,end:($s+1)},first_id:7}}' inputs.jsonl > truth.jsonl
jq -nc '{pair_id:"p",accepted:true,case_ids:["a","b"],component:"c",passage_sha256:("f"*64)}' > pairs.jsonl
jq -c '. as $x | ["aligned","exchanged","frozen"][] as $arm | (if $arm=="frozen" then 1
 else if ($arm=="aligned")==($x.case_id=="a") then 1 else 3 end end) as $s |
 {case_id,arm:$arm,model_sha256:("0"*64),read_sha256:((if $arm=="aligned" then "1" elif $arm=="exchanged" then "2" else "3" end)*64),
 prefix_u16le_sha256,query_prefix_index:5,candidate_count:4,pick:$s,selected:{kind:"source",prefix_index:$s,role:"user",token_id:7}}' inputs.jsonl > pred.jsonl
grade() {
  jq -ne --slurpfile pred "$1" --slurpfile inputs inputs.jsonl --slurpfile truth truth.jsonl \
    --slurpfile pairs pairs.jsonl -f "$src/score.jq"
}
grade pred.jsonl > result.json
jq -e 'INDEX(.arm) | .aligned.both_own==1 and .aligned.both_own_same_first_id==1 and
 .frozen.both_own==0 and .frozen.right_id_wrong_address==1 and
 .exchanged.both_partner==1 and .exchanged.both_own==0 and .exchanged.right_id_wrong_address==2' result.json >/dev/null
reject() {
  local name=$1 filter=$2 expected=$3
  jq -c "$filter" pred.jsonl > "$name.jsonl"
  if grade "$name.jsonl" > "$name.out" 2>"$name.err"; then echo "unexpected $name acceptance" >&2; exit 1; fi
  grep -Fq "$expected" "$name.err"
  printf '%s refused\n' "$name"
}
reject stale_address 'if .arm=="aligned" then .selected.prefix_index=2 else . end' 'source identity mismatch'
reject changed_prefix 'if .arm=="aligned" then .prefix_u16le_sha256=("e"*64) else . end' 'prompt or candidate list mismatch'
reject missing_row 'select(.arm!="frozen" or .case_id!="a")' 'incomplete, duplicate, unexpected'
reject duplicate 'if .arm=="aligned" then (.,.) else . end' 'incomplete, duplicate, unexpected'
reject false_noread 'if .arm=="aligned" then .selected={kind:"abstain"}|.pick=0 else . end' 'unqualified abstention'
echo 'finite aligned/exchanged/collapsed, same-token and five integrity checks passed'
