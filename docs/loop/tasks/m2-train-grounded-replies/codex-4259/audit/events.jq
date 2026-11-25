include "raw";

# The second-period action supplies only the repeated opener. Find it from
# the emitted word and earlier authenticated source, even off target.
def repeated_opening($lane; $prompt):
  ($prompt|length) as $start |
  [range(0; ($lane.steps|length)) as $i |
    $lane.steps[$i] as $step | $step.home_release_action as $action |
    select($action.decision=="selected" and $action.action=="repeat") |
    require($i>0 and $action.selected==read_word($step) and
      $action.selected.entry==[5,0,0,0,0] and $action.selected.source==$start and
      $action.selected.token==$lane.ids[0] and
      $action.release.home.generated_period==$start+$i-1 and
      carried_word($step)==$action.release.home.origin.period and
      read_word($lane.steps[$i-1]).source==$action.release.home.origin.period and $lane.ids[$i-1]==16;
      "repeat opener did not follow its physical second period") |
    {at:$i,read:$action.selected,witness:$action.release,
     successor:read_word($lane.steps[$i+1]),connector:read_word($lane.steps[$i+2]),
     exact_copied_opener:($i+2<($lane.ids|length) and
       $action.release.job.generated_value==$start+3 and
       all($lane.ids[:3][]; .!=1 and .!=16 and .!=33) and
       $lane.ids[$i:$i+3]==$lane.ids[:3] and
       read_word($lane.steps[$i+1]).source==$start+1 and
       read_word($lane.steps[$i+1]).entry==[6,0,0,0,0])}
  ] | require(length<=1; "more than one authenticated repeated opener per attempt") | .[0];

def observations($lane; $key):
  ($lane.steps|length) as $n |
  [range(0;$n) as $i | select($lane.steps[$i][$key]!=null) | {at:$i,record:$lane.steps[$i][$key]}] +
  (if $lane.terminal[$key]==null then [] else [{at:$n,record:$lane.terminal[$key]}] end) |
  require(length<=1; "duplicate one-shot " + $key);
def observation($lane; $key; $receipt):
  observations($lane;$key) | .[0] as $event |
  require($lane.receipt==null or $event==null or $receipt==$event.record;
    "attempt and step observations disagree for " + $key) |
  if $event!=null then $event elif $receipt!=null then
    require($lane.stop=="no_read" and $receipt.output==($lane.steps|length);
      "attempt-only observation is not an exhausted lookup") |
    {at:$receipt.output,record:$receipt}
  else null end;

def entry($lane; $prompt; $loci; $repeat; $source_policy):
  observation($lane;"repeat_value_entry";$lane.receipt.entry) as $event |
  if $event==null then null else
    $event.at as $at | $event.record as $r | read_word($lane.steps[$at]) as $attached |
    ($prompt+$lane.ids[:$at]) as $tape |
    require($repeat!=null and $repeat.exact_copied_opener and $at==$repeat.at+3 and
      $r.output==$at and $r.opener_output==$repeat.at and $at<48 and
      $r.policy==$source_policy and $r.emitted==$attached and
      ($r.original==null or $loci.job==null or $r.original==$loci.job) and
      ($r.rival==null or $loci.home==null or $r.rival==$loci.home) and
      ($r.candidate==null or (physical($r.candidate;$tape) and $r.candidate.entry==[4,0,0,0,0]));
      "repeated value proposal disagrees with copied opener, tape or raw attachment") |
    if $r.decision=="selected" then
      require($source_policy=="original" and $r.reason==null and
        $r.proposed==$r.selected and $r.selected==$attached and $r.original!=null and
        reads_from($attached;$r.original.source;$prompt) and $attached.entry==[7,0,0,0,0] and
        $lane.steps[$at].ordinary_cursor.transition=="acquired" and
        $lane.steps[$at].ordinary_cursor.source==$r.original.source and
        $lane.steps[$at].ordinary_cursor.period==$r.original.period;
        "selected repeat source did not acquire the original role/address cursor")
    elif $r.decision=="refused" then
      require($r.reason!=null and $r.selected==null and $r.native==$attached;
        "source refusal changed the native attachment")
    else
      require($r.decision=="native" and $source_policy=="native" and
        $r.selected==null and $r.native==$attached;
        "native repeat-source outcome changed the raw attachment")
    end |
    require($source_policy!="rival" or $r.proposed==null or
      ($r.decision=="refused" and $r.rival!=null and $r.original!=null and
       reads_from($r.proposed;$r.rival.source;$prompt) and $r.proposed.entry==[7,0,0,0,0] and
       $r.rival.source!=$r.original.source and
       $r.proposed.token==$prompt[$r.original.source] and $prompt[$r.rival.source+1]!=$prompt[$r.original.source+1]);
      "home control did not exercise the equal-ID wrong-address rejection") |
    $r + {at:$at,actual:$attached,raw_carried:carried_word($lane.steps[$at]),
      raw_cursor:$lane.steps[$at].ordinary_cursor,terminal:($attached==null),
      candidate_physical:physical($r.candidate;$tape),attached_physical:physical($attached;$tape),
      same_id_home_refused:($source_policy=="rival" and $r.proposed!=null and
        $r.decision=="refused" and $r.reason=="address_mismatch")}
  end;

def third($lane; $prompt; $loci; $repeat; $traj; $target; $decision_at; $release_policy):
  observation($lane;"third_release_action";$lane.receipt.release) as $event |
  if $event==null then null else
    $event.at as $at | $event.record as $r | $r.release as $proof |
    ($prompt|length) as $start | read_word($lane.steps[$at]) as $attached |
    ($prompt+$lane.ids[:$at]) as $tape |
    (if $repeat==null then null else
      $repeat.witness.job.generated_period+1 end) as $home_source |
    $r.home_opening_earlier as $earlier |
    (if $r.home_opening==null then $earlier==null else
      ($earlier|word) and $earlier+3<=$start and
      $repeat.witness.home.generated_value==$home_source+3 and
      $tape[$earlier:$earlier+3]==$tape[$home_source:$home_source+3] and
      $tape[$home_source+1:$home_source+3]==$prompt[$loci.home.source-2:$loci.home.source] and
      all(range(0;3); . as $n |
        reads_from(read_word($lane.steps[$home_source-$start+$n]);$earlier+$n;$prompt)) and
      carried_word($lane.steps[$home_source-$start])==$repeat.witness.job.origin.period and
      reads_from($r.home_opening;$home_source;$tape) and $r.home_opening.entry==[7,0,0,0,0]
    end) as $home_verified |
    require($repeat!=null and $traj!=null and $traj.cursor_complete and $at<48 and
      $at==$traj.period+1 and $r.output==$at and $r.policy==$release_policy and
      $proof.origin==$traj.span and $proof.generated_value==$start+$traj.at and
      $proof.generated_period==$start+$at-1 and $r.emitted==$attached and
      ($attached==null or carried_word($lane.steps[$at])==$traj.span.period) and
      ($r.candidate==null or (physical($r.candidate;$tape) and $r.candidate.entry==[4,0,0,0,0])) and $home_verified;
      "third action was not immediately after its verified original job period or its home opener is unphysical") |
    if $r.decision=="selected" then
      require($r.reason==null and $r.selected==$attached and $r.action==$release_policy and
        (if $release_policy=="stop" then $attached.token==1 and $attached.source==null and $lane.stop=="eos"
        elif $release_policy=="home" then $attached==$r.home_opening and physical($attached;$tape)
        else false end); "selected third action was not physically emitted")
    elif $r.decision=="refused" then
      require($r.reason!=null and $r.selected==null and $attached==$r.native;
        "third action refusal changed the native read")
    else
      require($r.decision=="native" and $release_policy=="native" and $r.selected==null and $attached==$r.native;
        "native release changed the native read")
    end |
    $r + {at:$at,actual:$attached,terminal:($attached==null),
      target_prefix_exact:($decision_at==$at and $target[:$at]==$lane.ids[:$at]),
      authentic_home:($r.home_opening!=null and $attached==$r.home_opening and $home_verified),
      home_opener_matches_target:($r.home_opening!=null and
        $tape[$home_source:$home_source+3]==$loci.home_opening),expected_home_source:$home_source}
  end;

def measurements($ref; $lane; $prompt; $loci; $source_policy; $release_policy):
  if $lane==null then null else
    $ref.expected as $target |
    repeated_opening($lane;$prompt) as $repeat |
    entry($lane;$prompt;$loci;$repeat;$source_policy) as $entry |
    trajectory($lane;$prompt;(if $repeat==null then null else $repeat.at+3 end);$loci.job) as $job |
    third($lane;$prompt;$loci;$repeat;$job;$target;$ref.decision_offset;$release_policy) as $release |
    (if $job==null then null else $job.period+1 end) as $after |
    ($repeat.exact_copied_opener==true and $repeat.at+3<48) as $entry_opportunity |
    ($entry_opportunity and $job.cursor_complete==true and $after<48) as $release_opportunity |
    require($source_policy==null or
      ($entry_opportunity==($entry!=null) and $release_opportunity==($release!=null));
      "raw verified gates and observed intervention opportunities disagree") |
    (if $repeat==null or $after==null then null else
      ($prompt|length) as $start |
      ($repeat.witness.job.generated_period+1) as $expected_opening |
      ($lane.ids[$after:$after+($loci.home_opening|length)]==$loci.home_opening) as $full_opening |
      {at:$after,read:read_word($lane.steps[$after]),expected_source:$expected_opening,
       authentic:($release.authentic_home==true or ($job.cursor_complete==true and
         reads_from(read_word($lane.steps[$after]);$expected_opening;($prompt+$lane.ids[:$after])) and
         $lane.ids[$expected_opening-$start:$expected_opening-$start+3]==$loci.home_opening)),
       complete_opening:$full_opening,opening_ids:$lane.ids[$after:$after+($loci.home_opening|length)],
       opening_reads:[$lane.steps[$after:$after+($loci.home_opening|length)][]|read_word(.)],
       trajectory:(if $full_opening then trajectory($lane;$prompt;($after+($loci.home_opening|length));$loci.home) else null end)}
    end) as $fourth |
    (if $repeat==null then null else $lane.steps[$repeat.at+3].home_entry end) as $nominal |
    {ids:$lane.ids,words:[$lane.steps[].words],stop:public_stop($lane.stop),end:$lane.stop,steps:($lane.steps|length),
     exact:($lane.stop=="eos" and $lane.ids==$target),
     first_wrong:first_error($target;$lane.ids;$lane.steps;0),
     first_later_wrong:(if $ref.decision_offset==null then null else first_error($target;$lane.ids;$lane.steps;$ref.decision_offset) end),
     first_wrong_after_actual_release:(if $release==null or $ref.decision_offset==null then null else
       first_error($target[$ref.decision_offset:];$lane.ids[$release.at:];$lane.steps[$release.at:];0) |
       if .==null then null else .offset+=$release.at end end),
     repeated_opening:$repeat,entry:$entry,nominal_entry:$nominal,third_job:$job,release:$release,fourth_home:$fourth,
     eligibility:{repeated_opening:($repeat!=null),
       witnessed_three_token_opening:($repeat.exact_copied_opener==true),
       can_try_entry:$entry_opportunity,
       original_job_period:($job.cursor_complete==true), can_try_release:$release_opportunity,
       exact_at_entry:($repeat!=null and $ref.home_decision_offset==$repeat.at and $lane.ids[:$repeat.at+3]==$target[:$repeat.at+3]),
       exact_at_release:($after!=null and $ref.decision_offset==$after and $lane.ids[:$after]==$target[:$after]),
       tried_entry:($entry!=null), tried_release:($release!=null)}}
  end;
