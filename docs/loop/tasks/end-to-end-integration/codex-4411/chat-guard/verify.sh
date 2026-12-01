#!/usr/bin/env bash
set -euo pipefail
if [[ $# != 2 ]]; then
    echo 'Usage: verify.sh OASST2_GZ SEALED_PACKET' >&2
    exit 2
fi
source=$1
packet=$2
expected=7a886a16ccfc1173c4f00a6897523e3c95b2785a86ee44a18a98f4f2807ee29b
[[ $(sha256sum "$source" | cut -d ' ' -f1) == "$expected" ]]
jq -en --slurpfile p "$packet/prompts.jsonl" --slurpfile k "$packet/provenance.jsonl" '
  ($k|INDEX(.case_id)) as $key |
  ($p|length)==32 and ($k|length)==32 and
  ($k|map(.tree_id)|unique|length)==32 and
  ($k|map(.case_id)|unique|length)==32 and
  ($k|[.[].message_ids[]]|length)==($k|[.[].message_ids[]]|unique|length) and
  ($p|map(.case_id)|unique|length)==32 and
  ([$p[]|select((.messages|length)==1)]|length)==16 and
  ([$p[]|select((.messages|length)>1)]|length)==16 and
  all($p[]; . as $row|.cap==128 and (.prefix_ids|length)<=384
    and .prefix_ids[0]==0 and (.prefix_ids[1:]|length)>0) and
  all($p[]; . as $row|$key[.case_id].earlier_assistant_turns==(.messages|length/2|floor)
    and (.messages|map(.role))==[range(0;(.messages|length))|if .%2==0 then "user" else "assistant" end]
    and ([.prefix_ids[]|select(.==1)]|length)==(.messages|length/2|floor)
    and all(.prefix_ids[1:][]; .>=1 and .<4096))
' >/dev/null
gzip -dc -- "$source" | jq -c \
  --slurpfile p "$packet/prompts.jsonl" --slurpfile k "$packet/provenance.jsonl" '
  def human($role):
    .role==$role and .lang=="en" and .review_result==true and .deleted==false and .synthetic==false;
  def recover($ids; $turns):
    ($turns[0]) as $turn |
    (.message_id==$ids[0] and .text==$turn.content and
      human(if $turn.role=="user" then "prompter" else "assistant" end)) and
    (if ($ids|length)==1 then any(.replies[]; human("assistant"))
      else any(.replies[]; recover($ids[1:];$turns[1:])) end);
  ($k|INDEX(.tree_id)) as $source | ($p|INDEX(.case_id)) as $prompts |
  select($source[.message_tree_id] != null) | $source[.message_tree_id] as $key |
  .tree_state=="ready_for_export" and (.prompt|recover($key.message_ids;$prompts[$key.case_id].messages))
' | jq -es 'if length==32 and all(.[];.==true) then {source_tree_joins:32,verbatim_authenticated_turns:true} else error("original tree join failed") end'
