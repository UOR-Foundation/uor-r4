#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 1 ]] || exit 2
observer=$1
root=/mnt/plexpool/uor-r4-corpus/runs
packet=$root/private-4416-p4-source-entry-packet.eYbbtkkn
natural=$root/20261127-codex-natural-reciprocal/custody-native-v2/native
roster=$root/20261127-codex-natural-reciprocal-repair/archive-result.6TbGOB4B/private-readback-repair/roster
(cd "$packet" && printf '%s  members.sha256\n' 60af9ced06108ea6f27e7867eb3949f97fe69bc2d4320ae120599589e935a3be | sha256sum --strict --status -c - && sha256sum --strict --status -c members.sha256)
out=$(mktemp -d "$root/codex-4416-ordinary-packet.XXXXXXXX")
cd "$out"
jq -esc 'group_by(.group_id)|map(if length==2 then . else error("unpaired row") end)|group_by(map(select(.address!=null))|length)|if length==2 and all(.[];length>=2) then [.[]|sort_by(.[0].group_id)|.[:2][][]|.case_id] else error("strata missing") end' "$packet/packet/internal-eval.truth.jsonl" > internal-ids.json
jq -esc 'map(.case_id) | if length==4 then . else error("controls") end' "$packet/packet/protected-controls.truth.jsonl" > control-ids.json
cat "$natural/train-input.jsonl" "$roster/blind/protected/input.jsonl" | "$observer" key | jq -c --slurpfile ii internal-ids.json --slurpfile cc control-ids.json 'select(.case_id as $id | (($ii[0]+$cc[0])|index($id))!=null) | {id:.case_id,messages:[{role:"user",content:.text}]}' > blind.jsonl
[[ $(wc -l < blind.jsonl) == 12 ]]
sha256sum blind.jsonl internal-ids.json control-ids.json > blind-seal.sha256
# References are assembled after sealing the client input. No grader row is a client message.
{ jq -c '{case_id,expected_ids}' "$natural/train-truth.jsonl"; jq -c '.[]|.openings[].cases[]|{case_id:.id,expected_ids:.target.expected_ids}' "$roster/protected.json"; } | "$observer" key > references.jsonl
jq -enc --slurpfile ii internal-ids.json --slurpfile cc control-ids.json --slurpfile t "$packet/packet/internal-eval.truth.jsonl" --slurpfile c "$packet/packet/protected-controls.truth.jsonl" --slurpfile it "$packet/packet/internal-eval.input.jsonl" --slurpfile ct "$packet/packet/protected-controls.input.jsonl" --slurpfile refs references.jsonl '
 ($it+$ct|INDEX(.case_id)) as $inputs | ($refs|INDEX(.case_id)) as $expected |
 ($t+$c)[] | .case_id as $id | select((($ii[0]+$cc[0])|index($id))!=null) |
 if (($inputs|has($id)) and ($expected|has($id))) then
 {case_id,group_id,partner_id,address,prefix_sha256,prefix_ids:$inputs[$id].prefix_ids,expected_ids:$expected[$id].expected_ids,
 split:(if ($ii[0]|index($id))!=null then "internal" else "controls" end)}
 else error("missing input or truth") end' > truth.jsonl
jq -es 'length==12 and (map(.case_id)|unique|length)==12 and (map(select(.expected_ids==null))|length)==2 and all(.[];(.address==null)==(.expected_ids==null))' truth.jsonl >/dev/null
sha256sum blind.jsonl internal-ids.json control-ids.json blind-seal.sha256 truth.jsonl references.jsonl > members.sha256
printf '%s\n' "$out"
sha256sum members.sha256
