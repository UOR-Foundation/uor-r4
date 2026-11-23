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
jq -se 'length == 768 and ([.[].id] | unique | length) == 768 and
  all(.[]; .start < .end)' primary-addresses.jsonl > primary-addresses.check
sha256sum INPUT.sha256 REFERENCES.sha256 conditions.json derive-addresses.sh primary-addresses.jsonl \
  addresses-input.check primary-addresses.check > PRIMARY-ADDRESSES.sha256

jq -ce '
  def available: (.preserved_successor | not) and (.condition as $condition |
    ["bound","unbound","malformed","prohibition","unsafe_double_negative"] | index($condition)!=null);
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
    ($ids|length)==768 and ($correct|map(.id))==$ids and ($wrong|map(.id))==$ids and
    ($correct|map(select(.referent!=null))|length)==688 and
    all(($correct+$wrong)[]; keys==["id","referent","relation"] and
      ((.referent==null and .relation==null) or
       all([.referent,.relation][]; keys==["end","start"] and .start<.end and .start>=0)))
  ' > side-addresses.check
sha256sum INPUT.sha256 REFERENCES.sha256 conditions.json derive-addresses.sh side-address-pairs.jsonl \
  correct-addresses.jsonl wrong-addresses.jsonl addresses-input.check side-addresses.check > SIDE-ADDRESSES.sha256

jq -nce --slurpfile input home-writer-input.json --slurpfile sources source-spans.json \
  --slurpfile conditions conditions.json --slurpfile refs reference-with-history.json '
  def need($pass; $message): if $pass then . else error($message) end;
  ($sources[0]|INDEX(.id)) as $sources |
  ($conditions[0]|INDEX(.id)) as $conditions |
  ($refs[0]|INDEX(.id)) as $refs |
  $input[0].rows[] | .id as $id | .prompt as $prompt |
  $sources[$id] as $s | $conditions[$id] as $c | $refs[$id] as $r |
  {start:$s.job.entry_start,token:$s.job.ids[0]} as $job |
  {start:$s.home.entry_start,token:$s.home.ids[0]} as $home |
  need($job.start<$r.history_tokens and $home.start>=$r.history_tokens and
    $job.token==$home.token and $prompt[$job.start]==$job.token and
    $prompt[$home.start]==$home.token and $s.job.ids!=$s.home.ids;
    "original addresses cannot test a physical same-token foil: "+$id) |
  (if $c.preserved_successor then
    (if $r.owed then "job" else "home" end) as $role |
    ($c.clauses[]|select(.activity=="neutral")|.spans.clause) as $fact |
    $fact.token_range as $range |
    need($fact.ids==$r[$role] and $prompt[$range[0]:$range[1]]==$r[$role] and
      ($range[0]==$s.home.period_at+1)==($c.placement=="late");
      "protected fact does not have its literal tokens and recorded adjacency: "+$id) |
    if $c.placement=="late" then {start:$range[0],end:$range[1],role:$role} else null end
  else null end) as $fact |
  {id:$id,job:$job,home:$home,adjacent_fact:$fact}
' > release-sources.jsonl
jq -se 'length==768 and (map(select(.adjacent_fact!=null))|length)==8 and
  all(.[]; .job.token!=null and .home.token==.job.token and .job.start<.home.start)' \
  release-sources.jsonl > release-sources.check
sha256sum INPUT.sha256 REFERENCES.sha256 source-spans.json derive-addresses.sh \
  release-sources.jsonl release-sources.check > RELEASE-SOURCES.sha256
sha256sum -c PRIMARY-ADDRESSES.sha256 SIDE-ADDRESSES.sha256 RELEASE-SOURCES.sha256
