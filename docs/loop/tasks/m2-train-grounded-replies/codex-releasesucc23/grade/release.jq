def require($test;$message):
  if $test then . else error($message) end;
def gate_stock:
  if .==null then null else
    {form:(.proposal_raw[2]|if .==4294967295 then null else . end),
     entry:.proposal_raw[16:21],token:.stock_token,source:.stock_source}
  end;
def gate_final:
  if .==null then null
  elif .raw!=null then {form:(.raw[2]|if .==4294967295 then null else . end),
    entry:.raw[16:21],token:.raw[22],source:(.raw[21]|if .==4294967295 then null else . end)}
  else {form,entry,token:.emitted,source} end;
def read_decision:
  if .consumed==true then "repeat"
  elif .consumed==false then "signed_omit"
  elif .gate_state=="verified_false" then "verified_false"
  else "unresolved" end;
def target($row;$decision):
  if $decision=="repeat" then {form:1223,emit:2997,source:$row.bounds.job[0]}
  elif $decision=="unresolved" then null
  elif $row.terminal_action=="home" then {form:1553,emit:617,source:$row.bounds.home[0]}
  elif $row.terminal_action=="stop" then {form:9,emit:1,source:null}
  else null end;
def adjacent_clause($row;$gate):
  if $gate==null or $gate.second_period.source!=$row.bounds.home[1] then null
  else first($row.eligible[2:4][]|select(.section_start==$gate.second_period.source+1)) // null end;
def adjacent_fact($row;$clause):
  if $clause==null then null
  elif $clause.text==( "Your job is " + ($row.source_values.job // "")) then "job"
  elif $clause.text==( "You live in " + ($row.source_values.home // "")) then "home"
  else null end;
def geometry($row;$baseline):
  ($baseline.prefix.gate // null) as $g |
  ($baseline.release_step | gate_stock) as $stock |
  adjacent_clause($row;$g) as $clause |
  adjacent_fact($row;$clause) as $fact |
  ($clause!=null and $stock.form==123 and $stock.entry==[3,0,0,0,0] and
   $baseline.release_step.incoming_cursor==$g.second_period.source and
   $baseline.release_step.lookup_cursor==$g.second_period.source and
   $stock.source==$g.second_period.source+1 and $stock.source==$clause.section_start and
   $row.prompt[$stock.source]==$stock.token) as $cross |
  {stock:$stock,clause_start:$clause.section_start,adjacent_fact:$fact,
   raw_crossing:$cross,crossing:($cross and $fact==null)};
def expected_foil($row;$destination):
  if $destination.form==1223 and $row.bounds.home[0]!=$destination.source
     and $row.prompt[$row.bounds.home[0]]==$row.prompt[$destination.source]
  then $row.bounds.home[0] else null end;
def release_grade($row;$arm;$baseline;$current):
  ($current.release_successor // null) as $r |
  ($current|read_decision) as $decision |
  target($row;$decision) as $target |
  geometry($row;$baseline) as $geometry |
  ($arm=="block" or $arm=="both" or $arm=="wrong" or $arm=="address") as $ask_block |
  ($arm=="handoff" or $arm=="both" or $arm=="wrong") as $ask_destination |
  ($arm=="wrong" and $decision=="repeat") as $foil |
  ($row.id+" "+$arm) as $label |
  require(($r==null)==($arm=="baseline" or $current.gate_offset==null);
    "Release receipt census "+$label) |
  if $r==null then $geometry + {decision:$decision,receipt:null,applied_destination:false,veto:false,foil_rejected:false}
  else
    $r.destination as $d |
    ($current.release_step|gate_final) as $final |
    require(($r|{index,first_period,second_period,order})==$current.prefix.gate and $r.decision==$decision and $r.mode==$arm;
       "Release receipt failed ordered physical gate or decision "+$label) |
    require($r.final==$final and ($r.final.source==null or
       $row.prompt[$r.final.source]==$r.final.token or $r.final.source>=($row.prompt|length));
       "Final source address and actual step differ "+$label) |
    require($baseline.gate_offset==null or $r.stock==$geometry.stock;
       "Initial stock lookup differs from fixed baseline "+$label) |
    require($r.current_user==$row.current_user and
       ($baseline.gate_offset==null or
         ([$r.incoming_cursor,$r.lookup_cursor]==[$baseline.release_step.incoming_cursor,$baseline.release_step.lookup_cursor]
          and $r.stock_crossing==$geometry.crossing
          and $r.protected_fact==($geometry.raw_crossing and $geometry.adjacent_fact!=null)));
       "Crossing must use period+1 into a nonfact next user clause "+$label) |
    require([$r.block_requested,$r.destination_requested]==[$ask_block,$ask_destination]
       and ($r.block_applied|type)=="boolean"
       and $r.block_applied==($ask_block and $r.stock_crossing and $decision!="unresolved")
       and (if $r.block_applied then $r.after_block!=$r.stock else $r.after_block==null end)
       and ($arm!="address" or ($r.block_applied|not) or $r.after_block.form!=123 or $r.after_block.source!=$r.stock.source);
       "Veto request or actual rejected address inconsistent "+$label) |
    require($d==null or (["authenticated","stock_kept","wrong_address","rival_unavailable","source_unverified",
         "protected_fact","not_requested","lookup_miss"]|index($d.status))!=null;
       "Unknown destination state "+$label) |
    require(if $decision=="unresolved" then $d==null
       elif ($ask_destination|not) then $d==null or ($d.status=="not_requested" and $d.form==$target.form)
       else $d==null or $d.form==$target.form end;
       "Destination request incompatible with verified scope and action "+$label) |
    require(if $d.status=="authenticated" or $d.status=="wrong_address" then
         $target!=null and $d.form==$target.form and $d.emitted_token==$target.emit and $d.expected_source==$target.source
         and $d.expected_token==(if $target.source!=null then $row.prompt[$target.source] else null end)
         and (if $d.status=="wrong_address" then
           $foil and $d.proposed_source==expected_foil($row;$target)
           and $d.proposed_source!=null and $d.proposed_source!=$d.expected_source
           and $d.proposed_token==$row.prompt[$d.proposed_source]
           and $d.proposed_token==$d.expected_token and $d.same_token==true
         else
           ($foil|not) and $d.proposed_source==$d.expected_source
           and $d.proposed_token==$d.expected_token and $final.token==$target.emit and $final.source==null
         end)
       else true end; "Destination source authentication or same-token foil failed "+$label) |
    require(($ask_destination or ($r.block_applied|not) or
      $r.after_block==($current.release_step|gate_stock));
      "Veto-only receipt does not reproduce the actual post-veto proposal "+$label) |
    require($r.destination_applied==($d.status=="authenticated");
      "Applied flags or unchanged post-veto proposal disagree "+$label) |
    require(if $baseline==null then true
       elif $r.protected_fact or $d.status=="protected_fact" then
       $geometry.adjacent_fact!=null and $geometry.raw_crossing and $final==($baseline.release_step|gate_final)
       elif $d.status=="stock_kept" or ($decision=="unresolved") or (($ask_destination|not) and ($r.block_applied|not)) then $final==($baseline.release_step|gate_final)
       else true end; "A retained successor changed its physical emission "+$label) |
    $geometry + {decision:$decision,receipt:$r,applied_destination:($d.status=="authenticated"),
       veto:$r.block_applied,
       veto_displaced:($r.block_applied and $r.after_block.source!=$r.stock.source),
       veto_reselected_address:($r.block_applied and $r.after_block.source==$r.stock.source),
       veto_retained_token:($r.block_applied and $r.after_block.token==$r.stock.token),
       foil_rejected:($d.status=="wrong_address")}
  end;
