def need($p;$s): if $p then . else error($s) end;
def diff($x;$y):
  first(range(0; ([($x|length),($y|length)]|max)) as $i | select($x[$i]!=$y[$i]) | $i) // null;
def bag: group_by(.)|map({value:.[0],n:length});
def old:
  walk(if type=="object" then del(.form_order) else . end);
def ckey: [.entry,.token,.source,.right,.wrong];
def rerank($precise):
  sort_by(if $precise then [-.right/(.right+.wrong+1),(if .entry[0]==1 then 1 else 0 end),-.right,.slot]
    else [-.right,.slot] end) | to_entries | all(.[];.key==.value.rank);
def pointer: [2,7,0,0,0];
def literal: [1,0,0,0,1541];
def expected_pair:
  [.[]|select(.entry==pointer and .right>=2 and .token!=null)|.slot][0] as $p |
  [.[]|select(.entry==literal and .right>=2 and .token!=null)|.slot][0] as $l |
  if $p!=null and $l!=null then [$p,$l] else null end;
def grade($g;$s;$pass;$arm;$prompt):
  $pass.form_order.event as $e |
  ($pass.reply|length) as $n |
  need($pass.reply==[$pass.steps[].emitted] and
    [$pass.steps[].index]==[range(0;$n)] and
    ([$pass.reply[]|select(.==1)]|length)==(if $pass.terminal=="eos" then 1 else 0 end) and
    (if $pass.terminal=="eos" then $pass.reply[-1]==1
     elif $pass.terminal=="limit" or $pass.terminal=="max_tokens" then $n==48
     elif $pass.terminal=="exhausted" then $pass.exhaustion.index==$n
     else false end); "terminal/steps \($g.id)") |
  $pass.home_span as $span |
  $pass.home_handoff.event as $handoff |
  $span.release_index as $release |
  (if $release==null then false else
    ($span.period_index==$release-1 and $span.period_source==$s.home_period and
     $pass.reply[$release-1]==16 and $pass.steps[$release-1].source==$s.home_period and
     $pass.home_release_lookup.incoming_cursor==$s.home_period and
     $pass.home_release_lookup.index==$release and
     $pass.home_entry.index==$release-($s.home_period-$s.home_start+1) and
     ($handoff.realized_source // $pass.home_entry.actual_source)==$s.home_start and
     $pass.home_entry.requested_source==$s.home_start and
     (if $handoff!=null then $handoff.index==$pass.home_entry.index and
       $handoff.realized_source==$s.home_start and $handoff.expected_source==$s.home_start
      else true end) and
     $pass.reply[$pass.home_entry.index:$release]==$s.home_tokens and
     [$pass.steps[$pass.home_entry.index:$release][].source]==[range($s.home_start;$s.home_period+1)])
    end) as $released |
  need(($release==null or $released); "unauthenticated release \($g.id)") |
  ([$pass.assistant_next[]?|select(.realized_next)]) as $next |
  need(($next|length)==1 and all($next[]; . as $step |
       .opener_source==$s.assistant_reply_range[0] and
       .realized_source==.opener_source+1 and .index==.opener_index+1 and
       .realized_token==$prompt[.realized_source] and
       $pass.steps[.opener_index].source==.opener_source and
       $pass.steps[.opener_index].emitted==$prompt[.opener_source] and
       $pass.steps[.index].emitted==.realized_token and
       $pass.steps[.index].source==.realized_source);
       "unverified captured assistant Next \($g.id)") |
  ($released and $pass.job_carry.anchor_index==$release) as $target |
  need($target==($e!=null); "trigger coverage \($g.id)") |
  (if $target then
    $e.decision.index as $i |
    $pass.job_carry.decisions[0].lookup as $lookup |
    need($i==$release+1 and $lookup.index==$i and
      $pass.reply[$release]==2997 and $pass.steps[$release].source==null and
      $pass.home_release_lookup.winner.entry==[1,0,0,0,2997] and
      $e.emitted_token==$pass.steps[$i].emitted and $e.emitted_source==$pass.steps[$i].source;
      "target anchor or emission \($g.id)") |
    need(all($e.rows[]; . as $r | ($r.prior|expected_pair)==$r.pair and
      (if $r.pair!=null then
       ([$r.prior[]|select(.slot==($r.pair[0]) or .slot==($r.pair[1]))|[.right,.wrong]]|unique|length)==1
       else true end) and
      ($r.prior|rerank($lookup.reads.precise)) and ($r.effective|rerank($lookup.reads.precise)) and
      ($r.prior|map(ckey)|sort)==($r.effective|map(ckey)|sort) and
      (if $r.swapped then $r.pair as $pair |
        $pair!=null and all($r.effective[]; .slot==(if .original_slot==$pair[0] then $pair[1]
          elif .original_slot==$pair[1] then $pair[0] else .original_slot end))
       else $r.prior==$r.effective end)); "physical candidates \($g.id)") |
    ([$e.rows[]|select(.swapped)]|length) as $swapped |
    need($swapped==(if $arm=="reversed" and any($e.rows[];.pair!=null) then 1 else 0 end) and
      $e.touched==($swapped==1); "scope of edit \($g.id)") |
    $e.winner as $w |
    (if $w==null then
      need($e.outcome!="form"; "unaccounted form winner \($g.id)") | null
     else
      $e.rows[$w.row] as $winning_row |
      ([$winning_row.effective[] | select(.right>=2 and .token!=null)]|min_by(.rank)) as $chosen |
      ($prompt|length)-8 as $pointer_address |
      need(($chosen|{slot,original_slot,entry,token})==($w|{slot,original_slot,entry,token}) and
        $w.entry==$lookup.winner.entry and $w.token==$lookup.winner.token and
        $winning_row.history==$lookup.winner.history and $winning_row.tail==$lookup.winner.tail and
        $w.source==$lookup.winner.source and $e.outcome=="form" and
        (if $w.entry==pointer then $w.source==$pointer_address and $w.token==$prompt[$pointer_address]
         elif $w.entry==literal then $w.source==null and $w.token==1541
         else ($w.source==null or $w.token==$prompt[$w.source]) end);
        "wrong ranked/physical winner \($g.id)") |
      {slot:$w.slot,original_slot:$w.original_slot,entry:$w.entry,token:$w.token,
       source:$w.source,relative_to_question_end:(if $w.source==null then null else $w.source-$s.terminal_address end),
       final_question_token:$s.terminal_token,
       pointer_candidate:([$winning_row.prior[]|select(.entry==pointer)|{source,token}][0])}
     end) as $winner |
    {index:$i,swapped:$swapped,winner:$winner,outcome:$e.outcome}
   else null end) as $choice |
  diff($pass.reply;$g.gold) as $wrong |
  {exact:($wrong==null and $pass.terminal=="eos"),terminal:$pass.terminal,
   released:$released,assistant_next:$pass.assistant_next, handoff:$handoff,
   empty:$pass.empty_read,discarded:$pass.discarded,
   retry_events:$pass.miss_events, choice:$choice,
   wrong:(if $wrong==null then null else
     {i:$wrong,need:$g.gold[$wrong],got:$pass.reply[$wrong],
      step:$pass.steps[$wrong],exhaustion:(if $wrong==$n then $pass.exhaustion else null end),
      phase:(if $choice==null then "before_choice" elif $wrong<$choice.index then "before_choice"
             elif $wrong==$choice.index then "choice" else "after_choice" end),
      lookup:([($pass.job_carry.decisions[]?.lookup),$pass.home_release_lookup,
          $pass.job_carry.restore_lookup,$pass.third_period.lookup]|map(select(.index==$wrong))|first)}
     end)};
def arm($g;$s;$r;$name;$prompt):
  $r.baseline as $b |
  need($r.prompt==$prompt and $b.reply==$b.passes[-1].reply and
    [$b.passes[].empty_read]==(if $b.empty_read_retry then [false,true] else [false] end) and
    [$b.passes[].discarded]==(if $b.empty_read_retry then [true,false] else [false] end);
    "retry/returned disposition \($g.id)") |
  {first:grade($g;$s;$b.passes[0];$name;$prompt),
   returned:grade($g;$s;$b.passes[-1];$name;$prompt),retry:$b.empty_read_retry};
def off_scope($n;$r;$id):
  reduce $r.baseline.passes[] as $rp (.;
    ([$n.baseline.passes[]|select(.empty_read==$rp.empty_read)]|first) as $np |
    if $np==null then .
    elif $rp.form_order.event==null then need(($rp|old)==($np|old);"off-trigger state changed \($id)")
    else
      $rp.form_order.event as $re | $np.form_order.event as $ne | $re.decision.index as $i |
      need($re.decision==$ne.decision and
        ($re.rows|map(del(.effective,.swapped)))==($ne.rows|map(del(.effective,.swapped))) and
        $rp.steps[:$i]==$np.steps[:$i] and $rp.home_span==$np.home_span and
        $rp.home_release_lookup==$np.home_release_lookup and
        $rp.assistant_next==$np.assistant_next and $rp.home_handoff==$np.home_handoff;
        "pre-choice state changed \($id)")
    end);
($manifest[0]|map(.id)|sort) as $ids |
need(($ids|length)==384 and ($ids|unique)==$ids and
 all([$gold[0],$tip[0],$input[0].rows,$prior[0],$native[0],$reverse[0]][];
   (map(.id)|sort)==$ids); "all 384 expected IDs required") |
(INDEX($gold[0][];.id)) as $g | (INDEX($tip[0][];.id)) as $s |
(INDEX($input[0].rows[];.id)) as $d | (INDEX($prior[0][];.id)) as $p |
(INDEX($native[0][];.id)) as $n | (INDEX($reverse[0][];.id)) as $r |
[$manifest[0][] as $m | $m.id as $id | $g[$id] as $g | $s[$id] as $s |
 $d[$id].prompt as $prompt |
 need($g.ending==$m.ending and $g.intent==$m.intent and $g.pair==$m.pair_id and
   $g.gold==$g.job+$g.home+$g.job+(if $m.intent=="continue" then $g.home else [] end)+[1] and
   $prompt[$s.home_start:$s.home_period+1]==$g.home[3:] and
   $prompt[$s.job_start:$s.job_period+1]==$g.job[3:] and
   $prompt[$s.terminal_address]==$s.terminal_token and $s.terminal_address==($prompt|length)-8 and
   ($n[$id]|old)==$p[$id]; "reference or predecessor parity \($id)") |
 off_scope($n[$id];$r[$id];$id) |
 $m | {id,ending,wording,assignment,value_pair,pair:.pair_id,intent,matched_group,
         native:arm($g;$s;$n[$id];"native";$prompt),
         reversed:arm($g;$s;$r[$id];"reversed";$prompt),
         first_delta:diff($n[$id].baseline.passes[0].reply;$r[$id].baseline.passes[0].reply),
         returned_delta:diff($n[$id].baseline.reply;$r[$id].baseline.reply)}]
