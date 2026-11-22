include "bank";
include "locator";

include "physical";
include "action-oracle";
def compare_votes($trace;$vote;$clause):
  ($trace.feature.stop_matches|sort)==$vote.stop_matches and
  ($trace.feature.home_matches|sort)==$vote.home_matches and
  ($trace.feature|del(.clause,.action_interpretation,.stop_matches,.home_matches))==
    ($vote|del(.state,.stop_matches,.home_matches)) and $trace.feature.clause==$clause;
def span_agrees($got;$label):
  if $label==null then $got==null
  else $got!=null and [$got.byte_start-1,$got.byte_end-1]==$label.byte_range and
       [$got.token_start,$got.token_end]==$label.token_range end;
def contains($locator;$span):
  $span!=null and $locator.byte_start!=null and
  $locator.byte_start<=$span.byte_range[0]+1 and $locator.byte_end>=$span.byte_range[1]+1 and
  all(range($span.token_range[0];$span.token_range[1]); . as $address | any($locator.token_offsets[];.==$address));
def signed($arm;$features;$ann;$locator;$old;$tape;$chunks;$start):
  $features.action_interpretation as $feature |
  if $arm=="clause" or $arm=="carry-stop" or $arm=="carry-home" then
    assert($feature==null;"old arm gained interpretation") |
    {old:$old}
  else
    expected_interpretation($arm;$old;$locator;$tape;$chunks;$start) as $expected |
    assert($feature==$expected;"independent action, polarity, and exact address replay "+$arm) |
    {old:$old, report:{
      disposition:$feature.disposition, action_exact:(span_agrees($feature.action.anchor;$ann.action) and $feature.action.kind==$ann.action.role),
      negator_exact:span_agrees($feature.negator;$ann.negator),expected_binding:$ann.governs_action,
      actual_binding:$feature.binding,applied_polarity:$feature.polarity,receipt:$feature
    }}
  end;
($strict[0].rows|INDEX(.id)) as $packet |
($stock[0]|INDEX(.id)) as $stock_by_id |
($refs[0]|INDEX(.id)) as $refs_by_id |
($annotations[0]|INDEX(.id)) as $ann_by_id |
(add|group_by(.id)) |
map(.[0] as $row |
  $packet[$row.id].prompt as $prompt |
  $ann_by_id[$row.id] as $label |
  ($stock_by_id[$row.id].history_tokens+4) as $start |
  (($prompt|length)-6) as $end |
  [$prompt[$start:$end][]|$pieces[0][.]] as $chunks |
  locate($chunks;$start;$end) as $locator |
  votes($prompt;$locator.token_offsets;$keys[0]) as $clause |
  votes($prompt;[range($start;$end)];$keys[0]) as $whole |
  assert((map(.arm)|sort)==["action-buffer","bound-negator","carry-home","carry-stop","clause","global-negator"];
    "incomplete arms "+$row.id) |
  (map(select(.arm=="clause"))|first|.passes) as $baseline |
  (map(. as $arm|{key:.arm,value:(.passes|map(
    . as $pass |
    .instruction_carry as $trace |
    ($arm.arm|startswith("carry-")) as $forced |
    (if $forced then $whole else $clause end) as $vote |
    (if $forced then null else $locator end) as $span |
    assert((.has_same_phase_control|not) or .prefix_parity;
      "changed pre-lookup prefix or either miss evidence "+$row.id+" "+$arm.arm) |
    assert(compare_votes($trace;$vote;$span);
      "baseline geometric vote replay "+$row.id+" "+$arm.arm) |
    signed($arm.arm;$trace.feature;$label;$locator;$vote.state;$prompt;$chunks;$start) as $interpreted |
    (if $interpreted.report==null then $vote.state
     else ($interpreted.report.receipt.proposed_state // $vote.state) end) as $state |
    ($baseline|map(select(.phase==$pass.phase))|first) as $original |
    read($arm.arm;$state;$original;$refs_by_id[$row.id].home[0]) +
      {interpretation:$interpreted.report}
    ))})|from_entries) as $arms |
  assert(([$arms[][0].placements]|unique|length)==1 and
         ([$arms[]|.[]|select(.phase==1 and .reached)|.placements]|unique|length)<=1;
    "same physical entries across treatments for each observed phase "+$row.id) |
  (if $row.intent=="stop" then [$arms["carry-stop"],$arms["carry-home"]]
   else [$arms["carry-home"],$arms["carry-stop"]] end) as [$matched,$crossed] |
  assert(all($matched[];.reached and .branch_exact and .exact) and all($crossed[];.reached and .wrong.relative==0);
    "supplied matched and crossed controls "+$row.id) |
  {id:$row.id,pair:$row.pair,ending:$row.ending,wording:$row.wording,intent:$row.intent,
   family:$label.family,expected_action:$label.action.role,expected_binding:$label.governs_action,
   declared:$label, baseline_votes:$clause, arms:$arms,
   locator:{status:$locator.status,range_exact:([$locator.byte_start-1,$locator.byte_end-1]==$label.clause.byte_range),
      action_covered:contains($locator;$label.action),negator_covered:contains($locator;$label.negator),
      range:$locator}}
)
