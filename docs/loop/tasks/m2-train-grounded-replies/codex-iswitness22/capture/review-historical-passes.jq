def check($ok; $what):
  if $ok then . else error($what) end;
def original:
  .is_witness as $w |
  if $w.outcome=="accepted" then .miss_events[$w.candidate_event].resolution="unresolved"
  else . end | del(.is_witness);

INDEX($input[0].rows[]; .id) as $rows |
INDEX($auth[0][]; .id) as $right |
INDEX($wrong[0][]; .id) as $negative |
[.[] as $old |
  $old.id as $id |
  $right[$id] as $a |
  $negative[$id] as $w |
  $rows[$id] as $s |
  check(($a | .baseline.passes |= map(original)) == $old;
    "retained/discarded physical or returned result drift: "+$id) |
  ($a.baseline.passes | to_entries)[] |
  .key as $pass | .value as $p |
  $w.baseline.passes[$pass].is_witness as $control |
  $p.is_witness as $evidence |
  if $evidence.outcome == "accepted" then
    $p.miss_events[$evidence.candidate_event] as $miss |
    $p.steps[$miss.index] as $step |
    check($control.outcome=="wrong_source_address" and $control.candidate_event==$evidence.candidate_event and
      $evidence.expected_source==$evidence.presented_source and
      $evidence.presented_source==$step.source and
      $control.expected_source==$step.source and $control.presented_source!=$step.source and
      [$evidence.presented_token,$control.presented_token,$step.emitted]==[435,435,435] and
      $control.presented_source==($s.job_entry_start-1) and
      $s.prompt[$control.presented_source]==435 and
      $p.reply[$step.source-($s.prompt|length)]==435 and
      $p.reply[$step.source-($s.prompt|length)-1]==1541 and
      $step.incoming_cursor+1==$step.source and $step.lookup_cursor+1==$step.source and
      $miss.decision.raw==$step.raw and $miss.decision.proposal_raw==$step.proposal_raw;
      "retained/discarded alternative or negative source drift: "+$id)
  else check($evidence.outcome==$control.outcome; "non-target outcomes diverged: "+$id) end |
  {pass:$pass,discarded:$p.discarded,outcome:$evidence.outcome,wrong:$control.outcome,
   other_unresolved:($evidence.retry_event_ordinals|length)}] |
group_by([.pass,.discarded,.outcome,.wrong]) |
map({pass:.[0].pass,discarded:.[0].discarded,outcome:.[0].outcome,wrong:.[0].wrong,
  rows:length,other_unresolved_range:(map(.other_unresolved)|[min,max])})
