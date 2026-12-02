def require($test; $reason): if $test then . else error($reason) end;
def endpoint($id; $s): {id:$id,start:$s.token_range[0],end:$s.token_range[1]};
def shifted($proof; $offset):
  $proof | .token_range |= map(. + $offset) | .previous_period += $offset | .period_at += $offset;
def valid_span($tape; $user; $s):
  $s.token_range[0] as $start | $s.token_range[1] as $end |
  $s.byte_range[0] as $b0 | $s.byte_range[1] as $b1 |
  $start < $end and $tape[$start:$end]==$s.ids
  and $tape[$end]==16 and $s.period_at==$end and $tape[$s.previous_period]==16
  and (($start==$s.previous_period+1)
    or ($start==$s.previous_period+2 and $tape[$start-1]==223))
  and ($s.ids|all(.!=16))
  and $user[$b0:$b1]==$s.text and $user[$b0-2:$b0]==". " and $user[$b1:$b1+1]==".";
def full_clause($tape; $s): $tape[$s.previous_period+1:$s.period_at+1];
def qualifier($tape; $user; $s):
  $s.token_range[0] as $start | $s.token_range[1] as $end |
  $s.byte_range[0] as $b0 | $s.byte_range[1] as $b1 |
  $start < $end and $tape[$start:$end]==$s.ids and $user[$b0:$b1]==$s.text;

. as $proof |
require(length==1216 and (map(.id)|unique|length)==1216
  and all([$man[0],$plans[0],$actions[0],$sources[0],$refs[0],$strict[0].rows,
    $conditions[0],$primary,$other,$first,$second][]; map(.id)==($proof|map(.id)));
  "case cardinality or order") |
[range(length) as $i |
  .[$i] as $span | $man[0][$i] as $m | $plans[0][$i] as $plan |
  $actions[0][$i] as $action | $sources[0][$i] as $source | $refs[0][$i] as $ref |
  $conditions[0][$i] as $c | $strict[0].rows[$i].prompt as $tape | $span.id as $id |
  $span.primary as $p | $span.other as $o |
  (if $m.location=="early" then [$p,$o] else [$o,$p] end) as [$f,$s] |
  require($primary[$i]==endpoint($id;$p) and $other[$i]==endpoint($id;$o)
    and $first[$i]==endpoint($id;$f) and $second[$i]==endpoint($id;$s)
    and shifted($plan.primary;$span.history_tokens)==$p and shifted($plan.other;$span.history_tokens)==$o
    and valid_span($tape;$m.turns[1];$p) and valid_span($tape;$m.turns[1];$o)
    and ($p.text+".")==$m.repeat_instruction and ($o.text+".")==$m.other_clause
    and ($f.text+".")==$c.first_clause and ($s.text+".")==$c.second_clause
    and $p.token_range[0]==$action.repeat_instruction.token_range[0]
    and $p.period_at+1==$action.repeat_instruction.token_range[1]
    and $s.token_range==$action.legacy_locator_clause.token_range
    and $f.previous_period==$source.home_period_at and $f.period_at==$s.previous_period
    and $s.period_at<$action.terminal_instruction.token_range[0]
    and $tape[:$span.history_tokens]==($ref.first_prompt+$ref.first_reply);
    ("wrong forced address, independently planned range, clause or history for "+$id)) |
  require((if $c.qualifier_placement==null then $action.repeat_scope==null and $action.repeat_operator==null
      else qualifier($tape;$m.turns[1];$action.repeat_scope)
      and $action.repeat_scope.text==$c.qualifier_text
      and ($action.repeat_scope.ids|length)==$c.qualifier_width end)
    and ($c.qualifier_constituents|map(.token_range |= map(. + $span.history_tokens)))==$action.repeat_scope_constituents
    and all($action.repeat_scope_constituents[];qualifier($tape;$m.turns[1];.));
    ("wrong scope constituent offsets or literal for "+$id)) |
  {pair:$c.pair_id,condition:$c.condition,location:$c.position,owed:$m.owed,family:$c.family,
    scope:$c.scope,referent:$c.referent,gold:$ref.gold,
    original_values:[$m.job_value,$m.home_value],source:($source|del(.id)),
    history:$tape[:$span.history_tokens],prefix:$tape[:$f.previous_period+1],
    suffix:$tape[$s.period_at+1:],
    primary:full_clause($tape;$p),other:full_clause($tape;$o),width:($tape|length),
    primary_delta:($p.token_range[0]-$p.previous_period),
    other_delta:($o.token_range[0]-$o.previous_period),
    matched_scope:(if $c.applicability_pair==null then null else
      {pair:$c.applicability_pair,applicability:$c.applicability,
        history:$tape[:$span.history_tokens],source:($source|del(.id)),
        qualifier_exterior:[$tape[:$action.repeat_scope.token_range[0]], $tape[$action.repeat_scope.token_range[1]:]],
        requested_action:$c.requested_action,action_body:$c.action_body} end)}
] as $cases |
($cases|map(del(.matched_scope))|group_by(.pair)) as $twins |
require(($twins|length)==608 and all($twins[]; length==2
  and (map(.location)|sort)==["early","late"]
  and (map(del(.location))|unique|length)==1);
  "placement twins differ outside the moved clauses") |
($cases | [.[].matched_scope|select(.!=null)] | group_by(.pair)) as $applicability_twins |
require(($applicability_twins|length)==256 and all($applicability_twins[]; length==2
  and (map(.applicability)|sort)==["APPLIES","WITHHOLD"]
  and (map(del(.applicability))|unique|length)==1);
  "applicability twins differ outside the matched qualifier token ranges") |
{rows:($cases|length), location_twins:($twins|length),
  applicability_twins_with_same_tape_exterior:($applicability_twins|length),
  matching_gold_facts_sources_history_and_exterior:($twins|length),
  exact_primary_addresses:($cases|length),exact_other_addresses:($cases|length),
  exact_first_addresses:($cases|length),exact_second_addresses:($cases|length),
  primary_standalone_leading_space:([$cases[]|select(.primary_delta==2)]|length),
  other_standalone_leading_space:([$cases[]|select(.other_delta==2)]|length),
  min_prompt_tokens:($cases|map(.width)|min),max_prompt_tokens:($cases|map(.width)|max)}
