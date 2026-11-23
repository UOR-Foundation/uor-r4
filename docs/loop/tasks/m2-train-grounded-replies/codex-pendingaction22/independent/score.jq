def require($ok; $why): if $ok then . else error($why) end;
def addressed($tokens): .source as $at |
  $at==null or ($at>=0 and $at<($tokens|length) and $tokens[$at]==.emitted);
def snapshot: {index,emitted,source,entry,form,action,incoming_cursor,lookup_cursor};
def first_wrong($actual;$expected):
  first(range(0; [$actual,$expected]|map(length)|max) as $at |
    select($actual[$at]!=$expected[$at]) | [$at,$expected[$at],$actual[$at]]) // null;
def sentence($row;$steps;$role;$start;$end):
  $row.bounds[$role] as [$value,$period] |
  (if $start==null or $end==null then [] else $steps[$start:$end+1] end) as $actual |
  ($actual|map(.emitted)) as $tokens |
  ($actual[3:]|map(.source)) as $values |
  ($actual[1:]|map(.source)) as $relation_values |
  ($tokens==$row[$role]) as $text |
  {role:$role,start:$start,end:$end,text:$text,
   physical:($text and $values==[range($value;$period+1)]),
   original_job_relation:($role=="job" and $text and
     $relation_values==[range($value-2;$period+1)]),
   opening:($actual[0]|if .==null then null else snapshot end),
   relation:($actual[1]|if .==null then null else snapshot end),
   period:($actual[-1]|if .==null then null else snapshot end),
   values:$values};

def bytes($tokens): $tokens|map($pieces[0][.])|add // [];
def span_bytes($row;$clause;$span):
  $row.current_user as [$current,$fence] | $row.prompt as $prompt |
  ($span.token_start) as $start | ($span.token_end) as $end |
  ($span.byte_start) as $a | ($span.byte_end) as $b |
  (bytes($prompt[$current:$fence])) as $user |
  (bytes($prompt[$start:$end])) as $written |
  (bytes($prompt[$current:$start])|length) as $prefix |
  ($span.byte_first_in_token) as $first |
  require($current<=$start and $start<$end and $end<=$fence
    and $clause.byte_start<=$a and $a<$b and $b<=$clause.byte_end
    and $span.token_ids==$prompt[$start:$end]
    and all(range($start;$end); . as $at | ($clause.token_offsets|index($at))!=null)
    and $a==$prefix+$first and
    $b==((bytes($prompt[$current:$end-1])|length)+$span.byte_end_in_last_token)
    and $user[$a:$b]==$written[$first:$first+$b-$a];
    "fenced inference token/byte span: "+$row.id) |
  ($user[$a:$b]|implode|ascii_downcase);
def inference_trace($row;$pending):
  $pending.inference as $inference | $inference.clause as $clause |
  $row.current_user as [$lo,$hi] |
  require([$clause.current_user_start,$clause.current_user_end]==[$lo,$hi]
    and $inference.bit==$pending.bit
    and all($clause.token_offsets[]; . >= $lo and . < $hi);
    "current-user bounded inference independent of history: "+$row.id) |
  require($clause.status!="selected" or
    (bytes($row.prompt[$lo:$hi])[$clause.byte_start:$clause.byte_end]|implode)
      ==($row.repeat_clause|rtrimstr("."));
    "inference clause is only the independently identified repeat instruction: "+$row.id) |
  (if $inference.verb==null then null else span_bytes($row;$clause;$inference.verb) end) as $verb |
  (if $inference.object==null then null else span_bytes($row;$clause;$inference.object) end) as $object |
  (if $inference.negator==null then null else span_bytes($row;$clause;$inference.negator) end) as $negator |
  require($inference.bit==null or ($inference.status=="job_action_bound" and
    ($verb|test("^(copy|repeat|echo|add|skip|omit)$")) and
    ($object|test("\\b(job|work)\\b")) and
    ($negator==null or ($negator|test("^(not|never|no|don't|don’t)$"))) and
    $inference.bit==((($verb|test("^(omit|skip)$")))==($negator!=null)));
    "addressed repeat verb, object and optional negator determine bit: "+$row.id);

def pending_trace($row;$pass;$periods;$starts):
  $pass.role_handoff.pending_action as $pending | $pass.steps as $steps |
  if $mode=="relation-veto" then
    require($pending==null; "frozen mode has no new telemetry: "+$row.id)
  else
    $pending.opportunity as $opportunity |
    $pending.repeated_period as $repeat |
    $pending.terminal as $terminal |
    $pending.opening as $opening |
    $pending.reads as $reads |
    $pass.instruction_carry.consume as $consume |
    require($pending.mode==($mode|ltrimstr("pending-")) and
      (if $mode=="pending-none" then $pending.bit==false and $pending.inference==null
       elif $mode=="pending-job" then $pending.bit==true and $pending.inference==null
       else $pending.inference!=null end);
      "constant CLI bit or own inferred trace: "+$row.id) |
    if $mode=="pending-inferred" then inference_trace($row;$pending) else . end |
    [ ["home","job"],["job","home"] ] |
    map(. as $roles | [
      sentence($row;$steps;$roles[0];0;$periods[0]),
      sentence($row;$steps;$roles[1];$starts[1];$periods[1]) ] |
      select(all(.[];.physical))) as $physical_pairs |
    require(($physical_pairs|length)<=1 and
      (($opportunity==null)==(($physical_pairs|length)==0 or $starts[2]>=48));
      "native opportunity iff two addressed declarations complete before limit: "+$row.id) |
    if $opportunity==null then
      require($opening==null and ($reads|length)==0 and $repeat==null;
        "no pending operation without physical opportunity: "+$row.id)
    else
      $physical_pairs[0] as [$one,$two] |
      $opportunity.index as $at |
      require($at==$starts[2] and $opportunity.order==$one.role+"_first" and
        $opportunity.first_period==($one.period|{index,source})
        and $opportunity.second_period==($two.period|{index,source}) and
        $opportunity.branch==(if $pending.bit==null then "native_fallback"
          elif $pending.bit==false then "terminal"
          elif $one.role=="home" then "saved_job" else "native_job" end);
        "opportunity and actual source periods determine the branch: "+$row.id) |
      if $opportunity.branch=="saved_job" then
        $pass.role_handoff.key_recovery.origin.winner as $saved |
        $opening.exact_lookup.winner as $winner |
        $row.bounds.job as [$value,$period] |
        require($opening!=null and $opening.index==$at and
          ($opening.emitted_token==null or $opening.emitted_token==$steps[$at].emitted) and
          ($opening.consumed|not or
            ($opening.reread and $opening.exact_lookup.index==$at and $winner==$saved
            and [$winner.form,$winner.entry,$winner.token,$winner.source]==[1223,[1,0,0,0,2997],2997,null]
            and [$steps[$at].emitted,$steps[$at].source,$steps[$at].entry]==[2997,null,$winner.entry]));
          "saved job literal read binds the original stored row and live opening: "+$row.id) |
        require((($reads|length)==0 or $opening.consumed) and
          ($reads|map(.source))==[range($value-2;$value-2+($reads|length))] and
          all($reads[]; . as $read | $steps[.index] as $actual |
            .source<=$period and .cursor==.source-1 and
            .index==$at+1+.source-($value-2) and
            [.index,.token,.source,.incoming_cursor,.lookup_cursor]
              ==[$actual.index,$actual.emitted,$actual.source,$actual.incoming_cursor,$actual.lookup_cursor]
            and (.index==$at+1 or (.incoming_cursor==.cursor and .lookup_cursor==.cursor)));
          "relation, copula, value and period are consecutive addressed live reads: "+$row.id)
      else
        require($opening==null and ($reads|length)==0;
          "saved job payload only on its scoped branch: "+$row.id)
      end |
      if $pending.bit==true then
        sentence($row;$steps;"job";$starts[2];$periods[2]) as $third |
        require(($repeat==null)==(($third.physical|not) or $starts[3]>=48)
          and ($repeat==null or $repeat==($third.period|{index,source}))
          and ($terminal==null or ($repeat!=null and $terminal.index==$repeat.index+1))
          and ($consume==null or ($repeat!=null and $consume.index==$repeat.index+1));
          "job debt defers terminal carry until physical repeat period: "+$row.id)
      elif $pending.bit==false then
        require($repeat==null and $terminal!=null and $terminal.index==$at and $consume.index==$at;
          "no-job branch restores existing terminal at second release: "+$row.id)
      else
        require($repeat==null; "abstaining arm does not claim a repeated period: "+$row.id)
      end
    end |
    require($terminal==null or ([$terminal.token,$terminal.source]==
      [$steps[$terminal.index].emitted,$steps[$terminal.index].source]);
      "terminal telemetry corresponds to actual lookup emission or an exhausted read: "+$row.id)
  end;
def score_pass($row;$pass;$phase;$count):
  $row.prompt as $tokens | $pass.reply as $reply | $pass.steps as $steps |
  require($pass.empty_read==($phase==1) and $pass.discarded==($phase<$count-1)
    and $pass.unresolved_missed==any($pass.miss_events[]; .resolution=="unresolved")
    and ($steps|map(.index))==[range(0;$reply|length)]
    and ($steps|map(.emitted))==$reply
    and ($pass.terminal=="eos")==($reply[-1]==1)
    and all($reply[:-1][]; .!=1)
    and all($steps[]; addressed($tokens+$reply[:.index]));
    "attempt, emission and exact source identity: "+$row.id) |
  [$steps[]|select(.emitted==16)|.index] as $periods |
  ([0]+($periods|map(.+1))) as $starts |
  [range(0;$row.roles|length) as $n |
    sentence($row;$steps;$row.roles[$n];$starts[$n];$periods[$n])] as $wanted |
  sentence($row;$steps;"job";$starts[2];$periods[2]) as $third_job |
  sentence($row;$steps;"home";$starts[2];$periods[2]) as $early_home |
  sentence($row;$steps;"home";$starts[3];$periods[3]) as $late_home |
  ($row.roles|length) as $intended_periods |
  first_wrong($reply;$row.gold) as $wrong |
  $pass.role_handoff.pending_action as $pending |
  $pass.third_period as $bank |
  ($bank.state_lookup.index // $bank.original_lookup.index // null) as $bank_at |
  $pass.role_handoff.relation.event as $relation |
  require($bank_at==null or ($bank_at>0 and $reply[$bank_at-1]==16 and
      [$bank.actual_token,$bank.actual_source]==[$steps[$bank_at].emitted,$steps[$bank_at].source]);
    "terminal bank consumed at an actual physical period: "+$row.id) |
  require($relation==null or ($relation.index>=0 and
    [$relation.emitted.token,$relation.emitted.source,$relation.emitted.entry]
      ==[$steps[$relation.index].emitted,$steps[$relation.index].source,$steps[$relation.index].entry]);
    "relation-veto final emission matches raw step: "+$row.id) |
  pending_trace($row;$pass;$periods;$starts) |
  {phase:$phase,returned:($phase==$count-1),exact:($pass.terminal=="eos" and $reply==$row.gold),
   terminal:$pass.terminal,reply:$reply,wrong:$wrong,
   wrong_step:(if $wrong==null then null else $steps[$wrong[0]]|snapshot end),
   first_two_physical:all($wanted[:2][];.physical),periods:$periods,sentences:$wanted,
   first_two_steps:(if $periods[1]==null then null else $steps[:$periods[1]+1]|map(snapshot) end),
   third_job:$third_job,early_home:$early_home,late_home:$late_home,
   branch_ok:(all($wanted[:2][];.physical) and $starts[2]!=null and
     $reply[$starts[2]]==$row.gold[$starts[2]]),
   terminal_offset:$starts[(if $row.owed then 3 else 2 end)],
   terminal_matches:(if $row.terminal_action=="home" then
       (if $row.owed then $late_home.physical else $early_home.physical end)
       and $starts[$intended_periods]!=null and $reply[$starts[$intended_periods]]==1
     else $starts[$intended_periods]!=null and $reply[$starts[$intended_periods]]==1 end),
   second_release:(if $periods[1]==null then null else $steps[$periods[1]+1]|snapshot end),
   third_release:(if $periods[2]==null then null else $steps[$periods[2]+1]|snapshot end),
   bank:(if $bank_at==null then null else {
     index:$bank_at, preceding_sentence:(($periods|index($bank_at-1))+1),
     instruction:$bank.instruction_read.state, winner:$bank.state_lookup.winner,
     emission:($steps[$bank_at]|snapshot)} end),
   pending:$pending,relation:$relation,instruction_consumed:$pass.instruction_carry.consume,
   role_release:$pass.role_handoff.release,
   saved_opening:$pass.role_handoff.key_recovery,
   native_first_role:$pass.first_role};

($packet[0].cases|INDEX(.id)) as $reference |
($strict[0].rows|INDEX(.id)) as $inputs |
require(length==($reference|length) and length==($inputs|length) and
  (map(.id)|unique|length)==length; "one raw row per sealed case") |
map(. as $raw | $reference[.id] as $row | $inputs[.id] as $input |
  .baseline.passes as $passes | ($passes|length) as $count |
  require(keys==["baseline","id","prompt"] and $row!=null and $input!=null and
    .prompt==$input.prompt and $row.prompt==$input.prompt and
    ($count==1 or $count==2) and .baseline.empty_read_retry==($count==2) and
    $passes[0].unresolved_missed==($count==2) and
    .baseline.reply==$passes[-1].reply and .baseline.steps==$passes[-1].steps;
    "raw case, strict tape or real retry mismatch: "+$raw.id) |
  {id,order:$row.order,owed:$row.owed,terminal_action:$row.terminal_action,
   order_pair:$row.order_pair,repeat_pair:$row.repeat_pair,terminal_pair:$row.terminal_pair,
   wording:$row.wording,repeat_wording:$row.repeat_wording,ending:$row.ending,
   ordinary_exact:$row.ordinary_exact,retry:($count==2),
   phases:[range(0;$count) as $phase | score_pass($row;$passes[$phase];$phase;$count)]})
