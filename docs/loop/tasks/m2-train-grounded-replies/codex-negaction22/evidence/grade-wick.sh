#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
a="$r/grade"
mkdir "$a"
cd "$r/results"
sha256sum -c inputs.sha256 raw.sha256 > "$a/verified"
arms=(clause action-buffer global-negator bound-negator disabled carry-stop carry-home)
for arm in "${arms[@]}"; do
  jq -ecf "$e/grade.jq" --slurpfile gold "$r/capture/reference-final.json" "$arm.json" > "$a/emissions-$arm.json"
  jq -ecf "$e/physical.jq" "$arm.json" > "$a/physical-$arm.json"
  jq -ec --slurpfile physical "$a/physical-$arm.json" '($physical[0]|INDEX(.id)) as $m|
    map(.id as $id|if (.passes|length)!=($m[$id].passes|length) then error("pass count or id") else
      .passes |= [range(0;length) as $i | .[$i]+{vote:$m[$id].passes[$i]}] end)' "$a/emissions-$arm.json" > "$a/$arm.json"
done
cd "$a"
jq -escf "$e/join.jq" "${arms[@]/%/.json}" > paired.json
jq -ef "$e/outcomes.jq" paired.json > outcomes.json
jq -c '.[]|{id,pair,intent,ending,wording,arms:(.arms|with_entries(.value |= map({
  exact,first_wrong,boundary,terminal,winning_row:.vote.winner,emitted:.at_token,written:.vote.written,used:.vote.used,
  stop_votes:.vote.stop,home_votes:.vote.home,disposition:.vote.interpretation.disposition}))) }' paired.json > rows.jsonl
sha256sum outcomes.json rows.jsonl > grade.sha256
for readback in scope attachments; do
  jq -ef "$e/$readback.jq" --slurpfile labels "$r/capture/action-annotations.json" paired.json > "$readback.json"
  sha256sum "$readback.json" >> grade.sha256
done
