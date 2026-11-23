def require($test; $message): if $test then . else error($message) end;
def endpoint($id; $s): {id:$id,start:$s.token_range[0],end:$s.token_range[1]};
def position($proof; $offset):
  $proof
  | .token_range |= map(. + $offset)
  | .previous_period += $offset
  | .period_at += $offset;
def valid_span($tape; $user; $s):
  $s.token_range[0] as $start | $s.token_range[1] as $end |
  $s.byte_range[0] as $b0 | $s.byte_range[1] as $b1 |
  $start < $end
  and $tape[$start:$end]==$s.ids
  and $tape[$end]==16 and $s.period_at==$end
  and $tape[$s.previous_period]==16
  and (($start==$s.previous_period+1)
    or ($start==$s.previous_period+2 and $tape[$start-1]==223))
  and ($s.ids|all(.!=16))
  and $user[$b0:$b1]==$s.text and $user[$b0-2:$b0]==". " and $user[$b1:$b1+1]==".";
def full_clause($tape; $s): $tape[$s.previous_period+1:$s.period_at+1];

. as $proof |
require(length==1024 and (map(.id)|unique|length)==1024
  and all([$man[0],$plans[0],$actions[0],$sources[0],$refs[0],$strict[0].rows,$pending,$neutral][];
    length==1024 and map(.id)==($proof|map(.id))); "case cardinality or order") |
[range(length) as $i |
  .[$i] as $span | $man[0][$i] as $m | $plans[0][$i] as $plan |
  $actions[0][$i] as $action | $sources[0][$i] as $source | $refs[0][$i] as $ref |
  $strict[0].rows[$i].prompt as $tape | $span.id as $id |
  $span.pending as $p | $span.neutral as $n |
  (if $m.location=="early" then [$p,$n] else [$n,$p] end) as [$first,$second] |
  require($pending[$i]==endpoint($id;$p) and $neutral[$i]==endpoint($id;$n)
    and (position($plan.pending;$span.history_tokens)==$p)
    and (position($plan.neutral;$span.history_tokens)==$n)
    and valid_span($tape;$m.turns[1];$p) and valid_span($tape;$m.turns[1];$n)
    and ($p.text+".")==$m.repeat_instruction and ($n.text+".")==$m.neutral_clause
    and $p.token_range[0]==$action.repeat_instruction.token_range[0]
    and $p.period_at+1==$action.repeat_instruction.token_range[1]
    and $second.token_range==$action.legacy_locator_clause.token_range
    and $first.previous_period==$source.home_period_at and $first.period_at==$second.previous_period
    and $second.period_at<$action.terminal_instruction.token_range[0]
    and $tape[:$span.history_tokens]==($ref.first_prompt+$ref.first_reply);
    ("wrong forced address, independently planned range, clause or history for "+$id)) |
  {id:$id, pair:$m.location_pair, location:$m.location, owed:$m.owed, family:$m.repeat_wording,
    scope:$m.scope_wording, job_wording:$m.job_wording, gold:$ref.gold,
    original_values:[$m.job_value,$m.home_value], source:($source|del(.id)),
    history:$tape[:$span.history_tokens], prefix:$tape[:$first.previous_period+1],
    suffix:$tape[$second.period_at+1:],
    pending:full_clause($tape;$p), neutral:full_clause($tape;$n), width:($tape|length),
    pending_delta:($p.token_range[0]-$p.previous_period),
    neutral_delta:($n.token_range[0]-$n.previous_period)}
] as $cases |
($cases|group_by(.pair)) as $twins |
require(($twins|length)==512 and all($twins[]; length==2
  and (map(.location)|sort)==["early","late"]
  and (map(del(.id,.location))|unique|length)==1);
  "placement twins differ outside the moved clauses") |
{rows:($cases|length), location_twins:($twins|length),
  matching_gold_facts_sources_history_and_exterior:($twins|length),
  exact_pending_addresses:($cases|length), exact_neutral_addresses:($cases|length),
  pending_standalone_leading_space:([$cases[]|select(.pending_delta==2)]|length),
  neutral_standalone_leading_space:([$cases[]|select(.neutral_delta==2)]|length),
  min_prompt_tokens:($cases|map(.width)|min), max_prompt_tokens:($cases|map(.width)|max)}
