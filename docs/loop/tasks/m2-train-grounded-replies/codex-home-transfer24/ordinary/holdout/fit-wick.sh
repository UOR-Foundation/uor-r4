#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
out=$(realpath -m "${1:?new calibration directory}")
mkdir "$out"; cd "$out"
jq -n '[range(0;7)|{id:tostring,pair:tostring,role:"fixture",expected:[7,8,1]}]' > refs
jq -nc '[[[7,8,1],"eos"], [[7,1],"eos"], [[7,8],"reader_exhausted"], [[7,8,6,1],"eos"], [[6,8,1],"eos"], [[7,8,1],"max_tokens"],[[],null]]
   | to_entries[]|. as $p | {id:(.key|tostring),exit:0,record:{turns:([{reply_ids:[1],stop:"eos"}]+(if .value[1]==null then [] else [{reply_ids:$p.value[0],stop:$p.value[1]}] end))}}' > a
jq -nef "$recipe/grade.jq" --slurpfile reference refs --slurpfile stock a --slurpfile candidate a > rows
jq -e 'length==7 and (map(.stock.exact)==[true,false,false,false,false,false,false]) and
  (map(.stock.first.offset)==[null,1,2,2,0,3,0]) and (map(.stock.first.actual)==[null,1,null,6,6,null,null]) and
  (.[6].stock.reached|not)' rows > fit.check
tail -n +2 a > missing
if jq -nef "$recipe/grade.jq" --slurpfile reference refs --slurpfile stock missing --slurpfile candidate a >/dev/null 2>&1; then exit 1; fi
cat a a > duplicates
if jq -nef "$recipe/grade.jq" --slurpfile reference refs --slurpfile stock a --slurpfile candidate duplicates >/dev/null 2>&1; then exit 1; fi
jq -ef "$recipe/summarize.jq" rows > summary
jq -e '.issued==7 and .stock.exact==1 and .stock.reached==6 and .stock.pairs_both_complete_distinct==0' summary > summary.check
sha256sum refs a rows summary fit.check summary.check > fit.sha256
