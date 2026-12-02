#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"

test ! -e primary-addresses.jsonl
test ! -e PRIMARY-ADDRESSES.sha256
test ! -e correct-addresses.jsonl
test ! -e wrong-addresses.jsonl
test ! -e SIDE-ADDRESSES.sha256
sha256sum -c INPUT.sha256 REFERENCES.sha256 > addresses-input.check
jq -c '
  .[] | .id as $id |
  (if .placement == "early" then .clauses[0] else .clauses[1] end) |
  .spans.clause.token_range |
  {id:$id,start:.[0],end:(.[1]-1)}
' conditions.json > primary-addresses.jsonl
jq -se 'length == 848 and ([.[].id] | unique | length) == 848 and
  all(.[]; .start < .end)' primary-addresses.jsonl > primary-addresses.check
sha256sum INPUT.sha256 REFERENCES.sha256 conditions.json derive-addresses.sh primary-addresses.jsonl \
  addresses-input.check primary-addresses.check > PRIMARY-ADDRESSES.sha256

jq -ce '
  def available: .condition as $condition |
    ["bound","unbound","malformed","prohibition","unsafe_double_negative"] | index($condition)!=null;
  def bounds: .token_range | {start:.[0],end:.[1]};
  def need($pass; $message): if $pass then . else error($message) end;
  def intersects($a;$b): $a[0]<$b[1] and $b[0]<$a[1];
  def side($id;$spans):
    {id:$id,referent:($spans.referent_supply|bounds),relation:($spans.relation|bounds)};
  .[] | .id as $id |
  if available then
    (.clauses[]|select(.activity=="primary")|.spans) as $correct |
    (.clauses[]|select(.activity=="neutral")|.spans) as $wrong |
    need(all(["referent_supply","relation"][]; . as $field |
       $correct[$field].text!=null and $correct[$field].text==$wrong[$field].text
       and $correct[$field].ids==$wrong[$field].ids
       and intersects($correct[$field].token_range;$correct.qualifier.token_range)
       and (intersects($wrong[$field].token_range;$correct.clause.token_range)|not)
       and (intersects($correct[$field].token_range;$wrong.clause.token_range)|not));
       "witness differs in literal identity or location for "+$id) |
    {correct:side($id;$correct),wrong:side($id;$wrong)}
  else
    {id:$id,referent:null,relation:null} as $none | {correct:$none,wrong:$none}
  end
' conditions.json > side-address-pairs.jsonl
jq -c .correct side-address-pairs.jsonl > correct-addresses.jsonl
jq -c .wrong side-address-pairs.jsonl > wrong-addresses.jsonl
jq -ne --slurpfile correct correct-addresses.jsonl --slurpfile wrong wrong-addresses.jsonl \
  --slurpfile input home-writer-input.json '
    ($input[0].rows | map(.id)) as $ids |
    ($ids|length)==848 and ($correct|map(.id))==$ids and ($wrong|map(.id))==$ids and
    ($correct|map(select(.referent!=null))|length)==688 and
    all(($correct+$wrong)[]; keys==["id","referent","relation"] and
      ((.referent==null and .relation==null) or
       all([.referent,.relation][]; keys==["end","start"] and .start<.end and .start>=0)))
  ' > side-addresses.check
sha256sum INPUT.sha256 REFERENCES.sha256 conditions.json derive-addresses.sh side-address-pairs.jsonl \
  correct-addresses.jsonl wrong-addresses.jsonl addresses-input.check side-addresses.check > SIDE-ADDRESSES.sha256
sha256sum -c PRIMARY-ADDRESSES.sha256 SIDE-ADDRESSES.sha256
