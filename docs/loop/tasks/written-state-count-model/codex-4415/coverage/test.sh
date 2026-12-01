#!/usr/bin/env bash
# All input IDs and cohort rows are generated fixtures. No model or source input.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -f "$work"/{open,gold,truth}.jsonl && rmdir "$work"' EXIT
jq -nc 'range(302) as $i|{case_id:($i|tostring),ids:[0,10,11,21,40,41,10,11,22,43,44,250,10,11]}' > "$work/open.jsonl"
jq -nc 'range(294) as $i|($i%2) as $q|{case_id:($i|tostring),group:($i/2|floor),start:([3,8][$q]),end:([6,11][$q]),swapped_case_id:(($i+1-2*$q)|tostring)}' > "$work/gold.jsonl"
jq -nc 'range(294) as $i|($i%2) as $q|([[21,40,41],[22,43,44]][$q]) as $s|{case_id:($i|tostring),passage_sha256:($i/2|floor),swapped_case_id:(($i+1-2*$q)|tostring),tape:(if $i<174 then "positive-positive" else "answerability" end),source_ids:$s,expected_ids:($s+[1]),response_lexical_offset:0}' > "$work/truth.jsonl"
jq -en --slurpfile open "$work/open.jsonl" --slurpfile gold "$work/gold.jsonl" --slurpfile truth "$work/truth.jsonl" -f "$here/census.jq" |
  jq -e '.pairs==87 and .first_differing_offset_histogram==[{offset:0,pairs:87}] and .first_token.gold_site==174 and .first_token.later_exact_blocks_gold==87 and .first_token.latest_is_gold_site==87 and .first_differing_both_gold_sites==87 and .first_differing_both_latest_gold_sites==0 and .third_token_inside_gold_source.latest_is_gold_site==174' > /dev/null
echo 'Verified 87 planted latest-wins and 87 planted latest-blocks cases.'
