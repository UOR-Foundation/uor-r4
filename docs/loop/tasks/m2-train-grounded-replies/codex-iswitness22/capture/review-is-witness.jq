def check($ok; $what):
  if $ok then . else error($what) end;
def strip: del(.baseline.passes[].is_witness);
def required: [.miss_events | to_entries[] | select(.value.resolution=="unresolved") | .key];
def qualifying:
  . as $p | [.miss_events | to_entries[] |
    select(.value.resolution=="unresolved" and .value.form==1223 and
      .value.dependency.kind=="pointer_stand" and .value.dependency.failure=="no_bound_stand" and
      .value.index==$p.job_is.event.index and
      $p.job_is.event.status=="supplied") | .key];

INDEX($input[0].rows[]; .id) as $inputs |
INDEX($baseline[0][]; .id) as $base |
INDEX($auth[0][]; .id) as $right |
INDEX($wrong[0][]; .id) as $wrong |
[.[] as $old |
  $old.id as $id |
  $base[$id] as $b |
  $right[$id] as $a |
  $wrong[$id] as $w |
  $inputs[$id] as $s |
  ($old.baseline.passes[0]) as $first |
  ($a.baseline.passes[0]) as $authorized |
  ($w.baseline.passes[0]) as $control |
  ($first | qualifying) as $q |
  check(($b|strip)==$old and ($w|strip)==$old; "predecessor or wrong arm drift: "+$id) |
  check(all($b.baseline.passes[], $w.baseline.passes[], $a.baseline.passes[];
    .is_witness.retry_event_ordinals == required); "wrong retry ordinals: "+$id) |
  check($first.steps==$authorized.steps and $first.reply==$authorized.reply;
    "changed first physical pass: "+$id) |
  if ($q|length)==0 then
    check(($a|strip)==$old; "nonqualifying row changed: "+$id) |
    {id:$id,accepted:false,outcome:$authorized.is_witness.outcome,other_unresolved:($first|required|length)}
  else
    $authorized.is_witness.candidate_event as $i |
    $first.job_is.event as $emission |
    $first.steps[$emission.index] as $step |
    ($s.job_entry_start-1) as $rival |
    check(($q|index($i))!=null; "unaccepted or misattributed historical candidate: "+$id) |
    check($step.emitted==435 and $step.source==$emission.successor_source and
      $emission.job_source+1==$step.source and $step.source>=($s.prompt|length) and
      $first.reply[$step.source-($s.prompt|length)]==435 and
      $first.reply[$emission.job_source-($s.prompt|length)]==1541 and
      $authorized.is_witness.expected_source==$step.source and
      $authorized.is_witness.presented_source==$step.source and
      $authorized.is_witness.presented_token==435 and
      $control.is_witness.candidate_event==$i and
      $control.is_witness.presented_source==$rival and $rival!=$step.source and
      $control.is_witness.presented_token==435 and $s.prompt[$rival-1:$rival+1]==[1541,435];
      "physical, presented, or rival source mismatch: "+$id) |
    check(($authorized.miss_events[$i].resolution=="is_alternative") and
      ($authorized.miss_events | .[$i].resolution="unresolved")==$first.miss_events;
      "original miss or unrelated miss changed: "+$id) |
    {id:$id,accepted:true,outcome:$authorized.is_witness.outcome,wrong_outcome:$control.is_witness.outcome,
      original_event:$i,physical_source:$step.source,rival_source:$rival,
      other_unresolved:($authorized|required|length),first_discarded:$first.discarded,
      authorized_discarded:$authorized.discarded}
  end] |
check(length==384 and any(.[]; .accepted) and any(.[]; .accepted and .other_unresolved>0);
  "missing coverage of historical target or independent retry") |
{rows:length,accepted:([.[]|select(.accepted)]|length),
  accepted_with_other_retry:([.[]|select(.accepted and .other_unresolved>0)]|length),
  outcomes:(group_by([.accepted,.outcome,.wrong_outcome,.first_discarded,.authorized_discarded]) |
    map({accepted:.[0].accepted,outcome:.[0].outcome,wrong_outcome:.[0].wrong_outcome,
      first_discarded:.[0].first_discarded,authorized_discarded:.[0].authorized_discarded,rows:length})),
  records:.}
