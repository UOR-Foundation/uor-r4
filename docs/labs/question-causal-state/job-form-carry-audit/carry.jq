include "common";
include "events";
include "probe";
include "lookup";


def verify_carry_lookup($d;$pass;$lookup;$at;$symbols;$original;$effective;$name):
  $pass.steps[$at] as $step |
  ($d.prompt+$pass.reply[:$at]) as $context |
  $pass.steps[$at-1].source as $cursor |
  require($lookup.index==$at and $lookup.state=="neutral" and
    $lookup.forms==$effective and $lookup.original_forms==$original and $original[0]==1223 and
    $lookup.home_already_present==($lookup.original_forms|index(1553)!=null) and
    $lookup.history==row_history($symbols;"own") and
    $lookup.incoming_cursor==$cursor and $lookup.lookup_cursor==$cursor and
    $lookup.ahead==(if $cursor!=null then $d.prompt[$cursor+1] else null end) and
    $lookup.empty_read==$pass.empty_read and
    $lookup.missed_before==any($pass.miss_events[];.index<$at) and
    $lookup.missed_after_forms==any($pass.miss_events[];.index<=$at) and
    ($lookup.reads|keys)==["across","agree","explain","precise","tail_row"] and
    all($lookup.reads[];type=="boolean") and
    (if $step==null then $pass.exhaustion.index==$at and $pass.exhaustion.lookup_cursor==$cursor
     else $step.raw==$step.proposal_raw and $step.source==$step.stock_source and
        $step.emitted==$step.stock_token and $step.lookup_cursor==$cursor end);
    "carry lookup altered effective history, cursor or emission \($name)") |
  require(all($lookup.rows[]; . as $row |
    (.stage|IN("answer","agreement")) and (.present|type)=="boolean" and
    (.present or .entries==[]) and ([.entries[].slot]==([.entries[].slot]|unique)) and
    all(.entries[]; . as $s |
        ($s.slot|is_u32) and ($s.entry|length)==5 and all($s.entry[];is_u32) and
        ($s.entry[0]|IN(1,2,3,4)) and ($s.right|is_u32) and $s.right>0 and ($s.wrong|is_u32) and
        ($s.right+$s.wrong)<67108864 and valid_source($context;$s.source) and
        (if $s.entry[0]==1 then $s.source==null and $s.token==$s.entry[4]
         elif $s.entry[0]==3 then
           $s.source==(if $cursor!=null and $cursor+1<($d.prompt|length) then $cursor+1 else null end) and
           $s.token==(if $s.source==null then null else $d.prompt[$s.source] end)
         elif $s.source==null then $s.token==null else $s.token==$context[$s.source] end) and
        $s.status==slot_status($s;false)));
     "native mask or slot eligibility differs \($name)") |
  traverse($lookup;$symbols) as $seen |
  if $seen.win==null then
     require($lookup.winner==null and $lookup.rows[$seen.next:]==[] and
       (if $step==null then $lookup.outcome=="exhausted"
        else $lookup.outcome=="ladder" and $step.kind==2 end);
       "native fallback replaced or mislabeled \($name)")
  else
     $lookup.winner as $winner |
     chosen_source($lookup;$seen.win;$lookup.rows[$seen.next:]) as $source |
     require($step!=null and $lookup.outcome=="form" and
       ($winner|row_key)==($seen.win.row|row_key) and $winner.entry==$seen.win.slot.entry and
       $winner.token==$seen.win.slot.token and $winner.source==$source and
       $step.raw[:6]==[(if $winner.tier=="own" then 0 else 1 end),$winner.form_index,$winner.form,
        (if $lookup.empty_read then 1 else 0 end),(if $winner.empty then 1 else 0 end),$winner.tail] and
       $step.raw[6:14]==$winner.history and $step.entry==$winner.entry and
       $step.emitted==$winner.token and $step.source==$source;
       "emitted result did not come from the winning native row \($name)")
  end;

def local_flag($p): $p|IN("history","both");
def form_flag($p): $p|IN("form","both");
def histories($pass;$anchor;$at):
  {global:history_symbols($pass.steps[:$at]),local:history_symbols($pass.steps[$anchor:$at])};
def verify_decision($d;$pass;$carry;$dec;$original;$i;$name):
  $carry.anchor_index as $start |
  histories($pass;$start;$i) as $before | histories($pass;$start;$i+1) as $after |
  (if $carry.local_history_enabled then "local" else "global" end) as $effective |
  $pass.steps[$i] as $s |
  require($dec.index==$i and $dec.effective_history==$effective and
    $dec.global_history_before==row_history($before.global;"own") and
    $dec.global_history_after==row_history($after.global;"own") and
    $dec.local_history_before==row_history($before.local;"own") and
    $dec.local_history_after==row_history($after.local;"own") and
    $dec.emitted_token==$s.emitted and $dec.emitted_source==$s.source;
    "private or global history drifted from actual emissions \($name)/\($i)") |
  verify_carry_lookup($d;$pass;$dec.lookup;$i;$before[$effective];$original;
     (if $carry.form_only then [1223] else $original end);$name);
def expected_decisions($pass;$anchor):
  ($pass.steps|length) as $n |
  ([$pass.steps[$anchor+1:][]|select(.emitted==16 or .emitted==1)][0]) as $ending |
  if $ending!=null then
    {indices:[range($anchor+1;$ending.index+1)],
     end:{index:$ending.index,reason:(if $ending.emitted==1 then "eos" else "period" end)}}
  else
    {indices:[range($anchor+1;$n+(if $pass.terminal=="exhausted" then 1 else 0 end))],
     end:{index:$n,reason:$pass.terminal}}
  end;
def verify_misses($d;$pass;$name):
  $pass.miss_events as $events |
  ($pass.job_carry.decisions // [] | INDEX(.[];.index|tostring)) as $by_index |
  require(($events|type)=="array" and $pass.missed==(($events|length)>0) and
    $pass.unresolved_missed==any($events[];.resolution=="unresolved") and
    ([$events[].index]|sort)==[$events[].index] and
    ([$events[]|[.index,.tier,.form,.history,.tail,.empty]]|unique|length)==($events|length);
    "selective miss disposition differs \($name)") |
  reduce $events[] as $event (.;
    $event.index as $i |
    $by_index[($i|tostring)] as $dec |
    if $dec==null then
      if $i==$pass.home_span.release_index then
        prove_event($d;($pass|.form_lookup=.home_release_lookup);$event;$name)
      elif $i==$pass.job_carry.restore_lookup.index then
        prove_event($d;($pass|.form_lookup=.job_carry.restore_lookup);$event;$name)
      else prove_event($d;$pass;$event;$name) end
    else
      histories($pass;$pass.job_carry.anchor_index;$i) as $before |
      $before[$dec.effective_history] as $syms |
      $dec.lookup.ahead as $ahead |
      require($event.history==row_history($syms;$event.tier) and
         $event.tail==row_tail($syms[-1];$ahead;$event.tier);
         "failed row did not use the carried lookup key \($name)") |
      # The common event checker expects global history. Both addresses
      # have already been independently reconstructed from the emissions.
      ($event|.history=row_history($before.global;$event.tier)|
               .tail=row_tail($before.global[-1];$ahead;$event.tier)) as $globalized |
      prove_event($d;($pass|.form_lookup=$dec.lookup);$globalized;$name)
    end);
def verify_carry($d;$pass;$route;$policy;$name):
  $pass.home_span.release_index as $seed |
  $pass.home_release_lookup.winner as $w |
  $pass.steps[$seed // -1] as $emitted |
  $pass.job_carry as $carry |
  ($policy!="baseline" and $seed!=null and $w.form==1223 and
     $w.entry==[1,0,0,0,2997] and $w.token==2997 and $w.source==null and
     $emitted.raw==$emitted.proposal_raw and $emitted.emitted==2997 and $emitted.source==null) as $expected |
  verify_misses($d;$pass;$name) |
  require(($carry!=null)==$expected; "carry activated without a real selected job opener \($name)") |
  if $carry==null then .
  else
    $route.promoted_forms as $original |
    expected_decisions($pass;$seed) as $timeline |
    require($carry.policy==$policy and $carry.anchor_index==$seed and $carry.form==1223 and
      $carry.anchor_token==2997 and $carry.anchor_source==null and
      $carry.form_only==form_flag($policy) and $carry.local_history_enabled==local_flag($policy) and
      $carry.anchor_global_history_after==row_history(history_symbols($pass.steps[:$seed+1]);"own") and
      $carry.anchor_local_history_after==row_history([2997];"own") and
      [$carry.decisions[].index]==$timeline.indices and $carry.end==$timeline.end and
      all($pass.steps[$seed+1:][];.raw==.proposal_raw and .attempt_source==null);
      "carry seed, stop, or subsequent emissions were rewritten \($name)") |
    reduce $carry.decisions[] as $dec (.;verify_decision($d;$pass;$carry;$dec;$original;$dec.index;$name)) |
    ($carry.end.index+1) as $after |
    (if $carry.end.reason=="period" and
       ($after<($pass.steps|length) or ($after==($pass.steps|length) and $pass.terminal=="exhausted"))
     then $after else null end) as $restore |
    require($carry.restore_lookup.index==$restore; "global lookup was not restored after the period \($name)") |
    if $restore==null then .
    else
      verify_carry_lookup($d;$pass;$carry.restore_lookup;$restore;
        history_symbols($pass.steps[:$restore]);$original;$original;$name) |
      require(all($pass.steps[$restore+1:][]; .form_index==null or .form==$original[.form_index]);
         "carried form persisted after restoration \($name)")
    end
  end;
