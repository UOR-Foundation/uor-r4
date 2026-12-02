def require($test; $reason): if $test then . else error($reason) end;
def census($rows): $rows | group_by(.condition,.family,.form,.position,.first_action,.second_action)
  | map({condition:.[0].condition,family:.[0].family,form:.[0].form,
    position:.[0].position,first_action:.[0].first_action,second_action:.[0].second_action,rows:length});
def action_pair($c; $action; $other):
  (if $c.position=="early" then [$action,$other] else [$other,$action] end)
    ==[$c.first_action,$c.second_action];

. as $conditions
| ($man[0]|INDEX(.id)) as $m
| ($refs[0]|INDEX(.id)) as $r
| require(length==1152 and (map(.id)|unique|length)==1152
    and map(.id)==($man[0]|map(.id)) and map(.id)==($refs[0]|map(.id)); "case count or identity")
| . as $all
| [.[] | . as $c | $m[.id] as $row | $r[.id] as $ref
    | select((
    ($row.turns[1]|split(". ")|.[2:4]|map(.+"."))==[$c.first_clause,$c.second_clause]
    and $row.location_pair==$c.pair_id and $row.location==$c.position
    and $row.condition==$c.condition and $row.stratum==$c.form
    and $row.repeat_wording==$c.family and $row.scope_wording==$c.scope and $row.job_wording==$c.referent
    and (if $c.condition=="conflict" then
      $row.neutral_clause==null and $ref.owed==null and $ref.gold==null and $ref.answer_text==null
      and $ref.intent==null and $ref.gold_origin==null and ($ref.sentences|length)==2
      and $c.form=="plain_familiar" and action_pair($c;"repeat";"no-repeat")
    elif $c.condition=="determinate" then
      $ref.gold[-1]==1 and ($ref.owed|type)=="boolean"
      and ($row.neutral_clause|contains(" job "))
      and action_pair($c;(if $ref.owed then "repeat" else "no-repeat" end);"neutral")
    else false end)
    )|not) | .id] as $invalid
| $all | require(($invalid|length)==0; ("literal or reference condition: "+($invalid[0:3]|join(","))))
| (group_by(.pair_id)) as $twins
| require(($twins|length)==576 and all($twins[]; sort_by(.position) | . as [$early,$late]
    | length==2 and $early.position=="early" and $late.position=="late"
    and $early.first_clause==$late.second_clause and $early.second_clause==$late.first_clause
    and $early.first_action==$late.second_action and $early.second_action==$late.first_action);
    "unbalanced clause-placement twins")
| (census($conditions)) as $breakdown
| require(([$breakdown[]|select(.condition=="conflict")]|length)==8
    and ([$breakdown[]|select(.condition=="determinate")]|length)==64
    and all($breakdown[]; .rows==16); "unequal family/form/action coverage")
| {rows:length, location_twins:($twins|length), determinate:([.[]|select(.condition=="determinate")]|length),
   conflicts:([.[]|select(.condition=="conflict")]|length), breakdown:$breakdown}
