# Read the client's public reply and the integer writer receipt independently.
# The only role labels and target strings in this file come from the evaluator.
def need($condition; $message): if $condition then . else error($message) end;
def wrong($gold; $sent):
  first(range(0; ([($gold|length), ($sent|length)]|max)) as $position
    | select($gold[$position] != $sent[$position])
    | {offset:$position,expected:$gold[$position],emitted:$sent[$position]}) // null;
def clean_end($ids): $ids[-1]==1 and ([$ids[]|select(.==1)]|length)==1;
def legacy($steps): [$steps[]? | {id:.words[22],address:.words[21],event:.ordinary_cursor.transition}];
def learned($steps): [range(0; $steps|length) as $i | $steps[$i] |
  (if $i==0 then [0,4294967295,4294967295,4294967295,4294967295]
   else $steps[$i-1].words[6:11] end) as $prior |
  need([.before.completed,.before.recent[0],.before.recent[1],.before.cursor,.before.period]==$prior;
    "writer predecessor differs from actual preceding emission") |
  need((.words|length)==11 and .words[3]==.candidate.token and .words[4]==.candidate.source;
    "learned writer receipt disagrees with emitted ID or address") |
  {id:.words[3],address:.words[4],kind:.words[0],end:.words[5],completed:.words[6],
   cursor:.words[9],active_end:.words[10]}];
def span($part; $base; $prompt; $steps):
  ($base + $part.source_start) as $start |
  ($base + $part.source_period) as $period |
  ($part.output_start + ($part.opener|length)) as $at |
  need($period>$start and $prompt[$start:($period+1)]==$part.body and $prompt[$period]==16;
    "reference span disagrees with actual conversation") |
  [range(0;1+$period-$start) as $i | $steps[$at+$i] as $step |
   {valid:($step.address==$start+$i and $step.id==$prompt[$start+$i]),
    verified:(if $step.kind!=null then
       ($step.kind==(if $i==0 then 2 else 4 end) and $step.end==$period and
        (if $start+$i==$period then $step.cursor==4294967295 and $step.active_end==4294967295
         else $step.cursor==$start+$i+1 and $step.active_end==$period end))
     else $step.event==(if $i==0 then "acquired" elif $start+$i==$period then "released" else "advanced" end) end)}] as $checks |
  {role:$part.role,expected_address:$start,expected_period:$period,
   actual_entry:($steps[$at].address // null),entry_at:$at,
   physically_complete:all($checks[];.valid),
   cursor_complete:all($checks[];.valid and .verified),
   first_lost:(first(range(0;($checks|length)) as $i|select($checks[$i].valid|not)|$i)//null)};
def read_case($r; $row):
  $row.record as $rec | $rec.turns[0] as $first | $rec.turns[1] as $turn |
  ($r.expected) as $gold | ($turn.reply_ids // []) as $sent |
  ($turn.role_action_trace // {}) as $ra | ($turn.question_reader_trace // {}) as $qr |
  (($ra.steps|length)>0 and $ra.fallback!=true) as $applied |
  (if $applied then learned($ra.steps) else legacy($qr.retry // $qr.first) end) as $last |
  (if $applied then $last else legacy($qr.first) end) as $initial |
  ([$initial[].id]) as $first_ids |
  ($first.prompt_ids+$first.reply_ids) as $history |
  need($gold[-1]==1 and (if $turn==null then
    $row.exit!=0 or ($rec.requested_turns==2 and ($rec.turns|length)==1 and
      $rec.completed_turns==0 and $first.stop!="eos" and ($first.reply_ids|clean_end(.)|not)) else
    ($row.exit==0 and ($first|.stop=="eos" and (.reply_ids|clean_end(.))) and
     [$first.user,$turn.user]==$r.turns and
     $turn.prompt_ids[:($history|length)]==$history and
     (if $r.second_suffix==null then ($turn.prompt_ids|length)>($history|length)
      else $turn.prompt_ids[($history|length):]==$r.second_suffix end) and
     [$last[].id]==$sent and (($turn.stop=="eos")==clean_end($sent))) end);
    "history, writer steps or EOS disagree for "+$row.id) |
  {id:$row.id,pair:$r.pair,role_pair:$r.role_pair,requested:$r.requested_order,
   fact:$r.fact,order:$r.order,wording:$r.wording,completion:$r.completion,
   turns:($rec.turns|length),used_learned:$applied,stop:$turn.stop,
   retries:(if $qr.retry!=null then 1 else ($ra.retries // 0) end),
   first_wrong:(if $turn==null then {reason:"no_second_turn"} else wrong($gold;$first_ids) end),
   returned_wrong:(if $turn==null then {reason:"no_second_turn"} else wrong($gold;$sent) end),
   first_turn_stop:$first.stop,
   first_exact:($first_ids==$gold and clean_end($first_ids)),
   exact:($sent==$gold and $turn.stop=="eos"),
   first_steps:($initial|length),returned_steps:($last|length),
   executed_steps:(($initial|length)+(if $qr.retry!=null then ($last|length) else 0 end)),
   first_prompt_ids:($first.prompt_ids|length),first_reply_ids:($first.reply_ids|length),
   second_prompt_ids:($turn.prompt_ids|length),returned_first:$sent[0],expected_first:$gold[0],
   boundary:(if $r.decision_offset==null then null else {offset:$r.decision_offset,
      expected:$gold[$r.decision_offset],emitted:$sent[$r.decision_offset]} end),
   spans:(if $turn!=null then [$r.units[]? |
      select(.source_start!=null and .source_period!=null and .body!=null and .opener!=null) |
      span(.; (($first.prompt_ids|length)+($first.reply_ids|length)); $turn.prompt_ids; $last)] else [] end)
  };
INDEX($refs[0][];.id) as $targets |
inputs as $row | $targets[$row.id] as $r |
need($r!=null and ($row.id|type)=="string"; "missing input identity "+$row.id) |
read_case($r;$row)
