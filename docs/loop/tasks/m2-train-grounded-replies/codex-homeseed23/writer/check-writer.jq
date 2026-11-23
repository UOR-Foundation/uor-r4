.[0] as $native | .[1] as $seed | .[2] as $rival |
def require($condition; $message): if $condition then . else error($message) end;
require([$native,$seed,$rival]|all(length==6); "fixture count") |
require(($rival|map(del(.baseline.passes[].home_handoff.event.seed))) == $native; "rival changed native path") |
[$design[0][] as $case |
 ($native[]|select(.id==$case.id)) as $n |
 ($seed[]|select(.id==$case.id)) as $s |
 ($rival[]|select(.id==$case.id)) as $r |
 require($n.home_locator==$s.home_locator and $n.home_locator==$r.home_locator and
    $n.home_locator.admitted_start==$case.home_entry_start; "reader drift") |
 [range($r.baseline.passes|length) as $i |
  $r.baseline.passes[$i].home_handoff.event as $re |
  $s.baseline.passes[$i].home_handoff.event as $se |
  if $re==null then {event:false}
  else
   require($se.index==$re.index and $se.winning_copy_source==$re.winning_copy_source and
     $se.seed.native_token==$re.seed.native_token and $se.seed.native_source==$re.seed.native_source and
     $se.seed.mode=="seed" and $re.seed.mode=="rival"; "handoff did not see the same native proposal") |
   require($se.seed.value_start==$n.home_locator.admitted_start and
     $se.seed.proposed_source==$se.seed.value_start and $se.seed.value_end==$n.home_locator.candidate.value_end and
     $se.seed.turn_end==$n.home_locator.current_user[1] and
     $se.seed.proposed_token==$n.prompt[$se.seed.value_start]; "offer does not bind original span") |
   require(if $case.assertion=="my_home" then
      $se.status=="invalid_home_source" and $se.seed.status=="source_unverified" and $re.seed.status=="source_unverified"
     else $se.seed.status=="latched" and $se.realized_source==$case.home_entry_start and
       $s.baseline.passes[$i].steps[$se.index].action=="home_handoff" and
       $s.baseline.passes[$i].steps[$se.index].source==$case.home_entry_start end; "seed validity") |
   require(if $case.mention_order=="home_first" then
      $re.seed.status=="wrong_address" and $re.seed.proposed_source==$case.foil_entry_start and
      $re.seed.proposed_token==$se.seed.proposed_token and $se.seed.proposed_source!=$re.seed.proposed_source
     else true end; "wrong-address offer") |
   {event:true,index:$se.index,seed:$se.seed.status,rival:$re.seed.status}
  end] as $attempts |
 {id:$case.id,assertion:$case.assertion,competitor:$case.competitor,terminal:$case.terminal_action,attempts:$attempts}
] | require(any(.[]; .assertion=="my_home" and any(.attempts[];.seed=="source_unverified")) and
  ([.[]|select(.terminal=="home" and .assertion=="now" and any(.attempts[];.rival=="wrong_address"))]|length)==2;
  "missing calibration gates")
