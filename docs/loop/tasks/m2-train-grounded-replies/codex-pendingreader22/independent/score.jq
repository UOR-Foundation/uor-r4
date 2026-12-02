def require($check;$why): if $check then . else error($why) end;
def bytes($tokens): $tokens | map($pieces[0][.]) | (add // []);
def first_wrong($actual;$gold):
  first(range(0; ([$actual,$gold]|map(length)|max)) as $at |
    select($actual[$at]!=$gold[$at]) | [$at,$gold[$at],$actual[$at]]) // null;
def period:
  if .==null then null else {index,source} end;
def physical($case;$steps;$role;$start;$end):
  $case.bounds[$role] as [$left,$right] |
  (if $start==null or $end==null then [] else $steps[$start:$end+1] end) as $span |
  (($span|map(.emitted))==$case[$role]) as $exact |
  ($span[3:]|map(.source)) as $sources |
  {role:$role,start:$start,end:$end,text:$exact,
   physical:($exact and $sources==[range($left;$right+1)]),
   sources:$sources,period:($span[-1]|period)};
def role_of:
  if .==2997 then "job" elif .==617 then "home" else "other" end;
def reader_span($case;$span):
  $case.current_user as [$lo,$hi] |
  $span.token_start as $a | $span.token_end as $b |
  $span.byte_first_in_token as $x | $span.byte_end_in_last_token as $y |
  ((bytes($case.prompt[$lo:$a])|length)+$x) as $begin |
  ((bytes($case.prompt[$lo:$b-1])|length)+$y) as $end |
  require($a>=$lo and $b<=$hi and $a<$b and $x>=0 and $y>0
    and $x<($pieces[0][$case.prompt[$a]]|length)
    and $y<=($pieces[0][$case.prompt[$b-1]]|length)
    and $begin<$end and [$span.byte_start,$span.byte_end]==[$begin,$end]
    and $span.token_ids==$case.prompt[$a:$b];
    "reader evidence exact byte and native token addresses in current user: "+$case.id) |
  {begin:$begin,end:$end,text:(bytes($case.prompt[$lo:$hi])[$begin:$end]|implode|ascii_downcase)};
def reader_evidence($case;$r;$op):
  require(($r|type)=="object" and ($r.status|type)=="string"
    and ($r.bit==null or ($r.bit|type)=="boolean")
    and ($r.bit!=null)==($r.status=="job_action_bound")
    and $r.consumption==(if $op==null then null else {index:$op.index,consumed_bit:$r.bit} end);
    "reader's actual consumed optional bit and physical boundary: "+$case.id) |
  ($case.repeat_clause|rtrimstr(".")|ascii_downcase) as $requested_clause |
  $case.current_user as [$lo,$hi] |
  ($r.clause|{begin:.byte_start,end:.byte_end,
    text:(bytes($case.prompt[$lo:$hi])[.byte_start:.byte_end]|implode|ascii_downcase)}) as $clause |
  require($r.clause.status=="selected" and [$r.clause.current_user_start,$r.clause.current_user_end]==[$lo,$hi]
    and all($r.clause.token_offsets[];. >= $lo and . < $hi)
    and $clause.text==$requested_clause;
    "reader clause is the pending instruction, with original physical evidence: "+$case.id) |
  ["verb","object","negator","count","scope"] |
  map(. as $kind | {kind:$kind,span:(if $r[$kind]==null then null else reader_span($case;$r[$kind]) end)}) |
  require(all(.[]; .span==null or ($clause!=null and .span.begin>=$clause.begin and .span.end<=$clause.end));
    "addressed reader operands are within the selected pending clause: "+$case.id) |
  (map({key:.kind,value:.span.text})|from_entries) as $texts |
  require($r.bit==null or ($texts.verb!=null and $texts.object!=null);
    "recognized reader bit has a verb and a role object: "+$case.id) |
  require($texts.object==null or ($texts.object|test("\\b(job|work|employment|workplace|occupation)\\b"));
    "reader's pending object binds the job role: "+$case.id) |
  {clause:$clause.text,verb:$texts.verb,object:$texts.object,negator:$texts.negator,count:$texts.count,scope:$texts.scope};
def pending($case;$pass;$periods):
  $pass.role_handoff.pending_action as $p |
  $p.inference as $inference |
  $inference.clause as $clause |
  $case.current_user as [$lo,$hi] |
  $p.opportunity as $op |
  (if $mode=="pending-force-true" then true elif $mode=="pending-force-false" then false else null end) as $forced |
  ($p.reader_inference // null) as $reader |
  require(($reader!=null)==($mode=="pending-reader");"reader receipt is exclusive to its arm: "+$case.id) |
  (if $reader!=null then reader_evidence($case;$reader;$op) else null end) as $reader_text |
  (if $forced!=null then $forced elif $reader!=null then $reader.bit else $p.bit end) as $effective |
  require(if $forced==null then ($p|has("intervention")|not)
    else $p.intervention=={forced_bit:$forced,consumption:
      (if $op==null then null else {index:$op.index,native_bit:$p.bit,consumed_bit:$forced} end)}
    end;
    "constant control consumed exclusively at the physical opportunity: "+$case.id) |
  require($p.mode=="inferred" and ($inference|type)=="object" and $p.bit==$inference.bit
    and ([$clause.current_user_start,$clause.current_user_end]==[$lo,$hi])
    and all($clause.token_offsets[]; . >= $lo and . < $hi)
    and ($clause.status!="selected" or
      (bytes($case.prompt[$lo:$hi])[$clause.byte_start:$clause.byte_end]|implode)
        ==($case.repeat_clause|rtrimstr(".")));
    "all opening policies retain fenced prompt-derived pending inference: "+$case.id) |
  require(all([$inference.verb,$inference.object,$inference.negator][]; .==null or
    (.token_start as $a | .token_end as $b |
     $a>=$lo and $b<=$hi and $a<$b and
     .token_ids==$case.prompt[$a:$b] and
     .byte_start==((bytes($case.prompt[$lo:$a])|length)+.byte_first_in_token) and
     .byte_end==((bytes($case.prompt[$lo:$b-1])|length)+.byte_end_in_last_token) and
     .byte_start>=$clause.byte_start and .byte_end<=$clause.byte_end));
    "pending verb, object and optional negator bind raw prompt intervals: "+$case.id) |
  [
    ["job","home"],["home","job"] |
    . as $roles |
    [
      physical($case;$pass.steps;$roles[0];0;$periods[0]),
      physical($case;$pass.steps;$roles[1];
        (if $periods[0]==null then null else $periods[0]+1 end);$periods[1])
    ] | select(all(.[];.physical))
  ] as $physical_pairs |
  require(($physical_pairs|length)<=1
    and (($op==null)==(($physical_pairs|length)==0 or $periods[1]>=47));
    "pending opportunity census from complete physical first two sentences: "+$case.id) |
  if $op==null then
    require($p.opening==null and $p.repeated_period==null and ($p.reads|length)==0;
      "pending branch requires a physical opportunity: "+$case.id)
  else
    $physical_pairs[0] as [$first,$second] |
    ($second.end+1) as $next |
    (if $effective==null then "native_fallback"
     elif $effective==false then "terminal"
     elif $first.role=="job" then "native_job" else "saved_job" end) as $branch |
    require([$op.index,$op.first_period,$op.second_period,$op.order,$op.branch]
      ==[$next,$first.period,$second.period,($first.role+"_first"),$branch];
      "pending opportunity uses actual addressed order and the prompt-derived bit: "+$case.id) |
    (physical($case;$pass.steps;"job";$next;$periods[2])) as $third |
    require($p.repeated_period==null or ($effective==true and $third.physical and $p.repeated_period==$third.period);
      "repeat period is sourced from original job declaration: "+$case.id) |
    require($p.terminal==null or
      ([$p.terminal.token,$p.terminal.source]==[$pass.steps[$p.terminal.index].emitted,$pass.steps[$p.terminal.index].source]
      and (if $effective then $p.repeated_period!=null and $p.terminal.index==$p.repeated_period.index+1
           elif $effective==false then $p.terminal.index==$next
           else true end));
      "pending terminal event matches actual consumed cursor boundary and emission: "+$case.id)
  end |
  $p|{bit,inference,opportunity,repeated_period,terminal,status,
      intervention:(.intervention//null),opening,reads,reader_inference:$reader,reader_text:$reader_text,
      effective:$effective};
def native_span($case;$span):
  $case.current_user as [$lo,$hi] |
  $span.token_start as $a | $span.token_end as $b |
  $span.byte_first_in_token as $x | $span.byte_end_in_last_token as $y |
  (bytes($case.prompt[$lo:$a])|length) as $left |
  (bytes($case.prompt[$lo:$b-1])|length) as $right |
  ($left+$x) as $begin | ($right+$y) as $end |
  require($a>=$lo and $b<=$hi and $a<$b and $x>=0 and $y>0
    and $x<($pieces[0][$case.prompt[$a]]|length)
    and $y<=($pieces[0][$case.prompt[$b-1]]|length)
    and $begin<$end and $span.token_ids==$case.prompt[$a:$b];
    "binder span matches current-user native token IDs: "+$case.id) |
  {begin:$begin,end:$end,text:(bytes($case.prompt[$lo:$hi])[$begin:$end]|implode|ascii_downcase)};
def opening_trace($case;$pass;$bind):
  if $bind==null then
    require($pass.first_role==null;"opening trace absent only with absent first-role trace: "+$case.id)
  else
    require($bind.mode=="slot-bind" and $bind.legacy_first==$pass.first_role.inferred and
      $bind.legacy_form==(if $bind.legacy_first=="home" then 1553 elif $bind.legacy_first=="job" then 1223 else null end);
      "opening receipt preserves original recognized role and form: "+$case.id) |
    require($bind.fallback==($bind.bindings==null)
      and ($bind.fallback or ([$bind.bindings[].ordinal]==[1,2]
        and ([$bind.bindings[].role]|sort)==["home","job"]))
      and (if $bind.fallback then $bind.effective_first==$bind.legacy_first
           else $bind.effective_first==$bind.bindings[0].role end)
      and ($pass.first_role.consume_index==null or
        ($pass.first_role.consume_index==0 and $pass.first_role.consumed==$bind.effective_first))
      and ($bind.status=="bound")==($bind.fallback|not);
      "runtime binder decision, abstention/fallback and actual consume are distinct: "+$case.id) |
    [
      $bind.evidence[] |
      . as $item |
      (native_span($case;.role_span)) as $role |
      (native_span($case;.cue_span)) as $cue |
      (native_span($case;.clause_span)) as $clause |
      require($role.begin>=$clause.begin and $role.end<=$clause.end
        and $clause.end<=($case.opening|length)+1 and $cue.end<=($case.opening|length)+1
        and (if $item.assignment.role=="job" then ($role.text|test("^(work|workplace|job|employment)$"))
             elif $item.assignment.role=="home" then ($role.text|test("^(home|residence|where i live)$"))
             else false end)
        and (if $item.relation=="ordinal" then
           ($cue.begin>=$clause.begin and $cue.end<=$clause.end and
            (if $item.assignment.ordinal==1 then ($cue.text|test("\\b(first|one|1)\\b"))
             elif $item.assignment.ordinal==2 then ($cue.text|test("\\b(second|two|2)\\b"))
             else false end))
          else $item.relation==$cue.text or ($item.relation=="then" and $cue.text=="followed by") end);
        "addressed opening clause, cues and role nouns: "+$case.id) |
      {assignment:$item.assignment,role:$role.text,cue:$cue.text}
    ] as $evidence |
    require($bind.fallback or
      all($bind.bindings[]; . as $binding | any($evidence[]; .assignment==$binding));
      "each successful binding backed by a role span and a cue: "+$case.id)
  end;
def phase($case;$pass;$index;$total):
  $pass.steps as $steps | $pass.reply as $reply |
  require($pass.empty_read==($index==1) and $pass.discarded==($index<$total-1)
    and $pass.unresolved_missed==any($pass.miss_events[];.resolution=="unresolved")
    and ($steps|map(.index))==[range(0;($reply|length))]
    and ($steps|map(.emitted))==$reply
    and ($pass.terminal=="eos")==($reply[-1]==1) and all($reply[:-1][];.!=1)
    and all($steps[]; (.source==null or
      (.source as $at | ($case.prompt+$reply[:.index]) as $tape |
       $at>=0 and $at<($tape|length) and $tape[$at]==.emitted)));
    "retry, EOS and each emitted physical source match the real tape: "+$case.id) |
  [$steps[]|select(.emitted==16)|.index] as $periods |
  [range(0;($case.roles|length)) as $slot |
    (if $slot==0 then 0 elif $periods[$slot-1]!=null then $periods[$slot-1]+1 else null end) as $begin |
    physical($case;$steps;$case.roles[$slot];$begin;$periods[$slot])] as $slots |
  ($slots[0].physical and $slots[1].physical) as $first_two |
  ($reply[0]|role_of) as $opening |
  ($pass.first_role.lookup.state_lookup.winner) as $winner |
  ($pass.first_role.slot_binding // null) as $bind |
  require($winner==null or
    ([$winner.token,$winner.source,$winner.form]==[$steps[0].emitted,$steps[0].source,$steps[0].form]
     and [$pass.first_role.lookup.emitted_token,$pass.first_role.lookup.emitted_source]
       ==[$steps[0].emitted,$steps[0].source]);
    "first winning D11 row, actual step and consumed opener agree: "+$case.id) |
  opening_trace($case;$pass;$bind) |
  pending($case;$pass;$periods) as $pending |
  ($slots[1].end // -1)+1 as $next |
  ($pass.terminal=="eos" and $reply==$case.gold) as $exact |
  {exact:$exact,exact_physical:($exact and all($slots[];.physical)),
   wrong:first_wrong($reply;$case.gold),reply:$reply,terminal:$pass.terminal,first_two:$first_two,
   opening_role:$opening,opener_ok:($opening==$case.roles[0]),
   branch_ok:($first_two and $reply[$next]==$case.gold[$next]),
   slots:$slots,binding:$bind,opportunity:$pending.opportunity,
   selection:{legacy:$pass.first_role.inferred,recognition:$pass.first_role.recognition,
              consumed:$pass.first_role.consumed,consume_index:$pass.first_role.consume_index,
              winner:$winner,step:$steps[0]},
   pending:$pending,retry:$pass.empty_read,discarded:$pass.discarded,
   first_wrong_step:(first_wrong($reply;$case.gold) as $w | if $w==null then null else $steps[$w[0]] end),
   last_step:$steps[-1],exhaustion:$pass.exhaustion,
   state:{before_pending:$steps[:($pending.opportunity.index // ($steps|length))],
          post_pending:$steps[($pending.opportunity.index // ($steps|length)):],
          opening:$pass.form_order,retry_policy:$pass.retry_policy,full_form_lookup:$pass.form_lookup,
          first_role:$pass.first_role,instruction_carry:$pass.instruction_carry,
          direct_retry_evidence:$pass.direct_retry_evidence}};

($packet[0].cases|INDEX(.id)) as $cases |
require(length==($cases|length) and (map(.id)|unique|length)==length; "raw record census") |
map(. as $r | $cases[.id] as $case | .baseline.passes as $passes |
    ($passes|length) as $total |
    require($case!=null and keys==["baseline","id","prompt"] and .prompt==$case.prompt
      and ($total==1 or $total==2) and .baseline.reply==$passes[-1].reply
      and .baseline.steps==$passes[-1].steps and $passes[0].unresolved_missed==($total==2)
      and .baseline.empty_read_retry==($total==2);
      "final attempt identity and raw prompt: "+$r.id) |
    {id,route:.baseline.form_route,phases:[range(0;$total) as $index | phase($case;$passes[$index];$index;$total)]})
