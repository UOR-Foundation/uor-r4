#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
out=$(realpath -m "$2")
scripts=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"
cd "$r/results"
sha256sum -c inputs.sha256 raw.sha256 > "$out/seals.check"
for arm in native ordinary nothing home; do
  jq -ef "$scripts/grade.jq" --slurpfile gold "$r/capture/reference-final.json" "$arm.json" > "$out/$arm.json"
done
cd "$out"
jq -esf "$scripts/paired.jq" {native,ordinary,nothing,home}.json > paired.json
jq -ef "$scripts/stats.jq" paired.json > outcomes.json
jq -c '.[]|{id,pair,ending,intent,wording,policies:[("native","ordinary","correct","swapped") as $a|.[$a] as $p|
  {arm:$a,retried:(($p|length)>1),first_exact:$p[0].exact,returned_exact:$p[-1].exact,
   first_wrong:$p[0].first_wrong,returned_wrong:$p[-1].first_wrong,boundary:$p[0].boundary,token:$p[0].at_token}]}' paired.json > rows.jsonl
jq 'sort_by(.pair)|group_by([.intent,.ending])|map(first)' paired.json > examples.json
sha256sum outcomes.json rows.jsonl examples.json > grade.sha256
for arm in native ordinary; do
  jq -ef "$scripts/lookup.jq" --slurpfile gold "$r/capture/reference-final.json" "$r/results/$arm.json" > "$arm-lookup-rows.json"
  jq -ef "$scripts/lookup-stats.jq" "$arm-lookup-rows.json" > "$arm-lookup.json"
done
sha256sum {native,ordinary}-lookup.json > lookup.sha256
for arm in native ordinary; do
  jq -ef "$scripts/wording.jq" --slurpfile diff "$r/capture/user-intent-diff.json" "$arm-lookup-rows.json" > "$arm-wording.json"
done
sha256sum {native,ordinary}-wording.json > wording.sha256
