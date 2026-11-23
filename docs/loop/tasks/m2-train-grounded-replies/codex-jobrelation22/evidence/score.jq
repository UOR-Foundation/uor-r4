def require($ok;$why):if $ok then . else error($why) end;
def first_error($a;$b):first(range(0;([$a,$b]|map(length)|max)) as $i |select($a[$i]!=$b[$i])|[$i,$b[$i],$a[$i]])//null;
def role($seq;$g):if $seq==$g.job then "job" elif $seq==$g.home then "home" else "other" end;
def slot($p;$g;$s;$begin;$end;$wanted):
 (if $end==null then [] else $p.reply[$begin:$end+1] end) as $seq |
 role($seq;$g) as $text_role |
 (if $wanted=="job" then [$s.job_entry_start,$s.job_value_end] else [$s.home_entry_start,$s.home_value_end] end) as $want |
 (if $end==null then [] else [$p.steps[$begin+3:$end+1][]|.source] end) as $read |
 {text_role:$text_role,as_requested:($text_role==$wanted),value_at_requested_address:($read==[range($want[0];$want[1]+1)]),authenticated:($text_role==$wanted and $read==[range($want[0];$want[1]+1)]),
  entry:($read[0]//null),period:($read[-1]//null),actual_read:$read,expected_addresses:$want,
  begin:$begin,end:$end};
def observed($p;$i):
 if $i==null or $p.steps[$i]==null then null else
 $p.steps[$i]|{index,action,emitted,source,form,entry,fallback,incoming_cursor,lookup_cursor} end;
def successor($p;$r;$g;$s):
 $p.role_handoff.release.index as $i|($s.job_entry_start-2) as $start|
 if $i==null or $p.role_handoff.key_recovery.consumed_token!=$g.job[0] then null else
 {opening:observed($p;$i),relation:[observed($p;$i+1),observed($p;$i+2)],
  value_entry:observed($p;$i+3),source_job:$start,source_value:$s.job_entry_start,source_period:$s.job_value_end,
  question_last:($r.prompt|length)-8,
  job_address:($p.steps[$i+1].source==$start and $p.steps[$i+1].emitted==$g.job[1]),
  is_address:($p.steps[$i+2].source==($start+1) and $p.steps[$i+2].emitted==$g.job[2]),
  full_opening:($p.reply[$i:$i+3]==$g.job[:3]),
  full_relation_to_period:([$p.steps[$i+1:$i+($g.job|length)][]|.source]==[range($start;$s.job_value_end+1)]
       and $p.reply[$i:$i+($g.job|length)]==$g.job),
  after_job:observed($p;$i+($g.job|length))} end;
def phase($r;$g;$s):
 . as $p|($r.prompt+$p.reply) as $tape|
 require(.reply==[.steps[].emitted] and all(.steps[];.source==null or
   (.source>=0 and .source<($r.prompt|length)+.index and $tape[.source]==.emitted));"step/source "+$r.id)|
 [.steps[]|select(.emitted==16)|.index] as $periods |
 (if $g.order=="job_first" then ["job","home"] else ["home","job"] end) as $roles|
 first_error(.reply;$g.gold) as $bad|
 {exact:(.terminal=="eos" and .reply==$g.gold),wrong:$bad,
  wrong_step:(if $bad!=null then (.steps[$bad[0]]|{index,form,form_index,emitted,source,entry,action,lookup_cursor,incoming_cursor}) else null end),terminal,
  first_opener:.reply[0],opener_ok:(.reply[0]==$g.gold[0]),form:.steps[0].form,
  opening_tokens:.reply[:4],opening_sources:[.steps[:4][]|.source],
  entry_gate:{phase:.home_gate.phase,home_address:.home_gate.requested_source,job_period:.home_gate.job_period_index},
  first:slot($p;$g;$s;0;$periods[0];$roles[0]),
  second:slot($p;$g;$s;(($periods[0]//-1)+1);$periods[1];$roles[1]),
  third:slot($p;$g;$s;(($periods[1]//-1)+1);$periods[2];"job"),
  first_release_step:(if $periods[0]!=null then $p.steps[$periods[0]+1]|{index,action,form,form_index,emitted,source,entry,incoming_cursor,lookup_cursor} else null end),
  second_release_step:(if $periods[1]!=null then $p.steps[$periods[1]+1]|{index,action,form,form_index,emitted,source,entry,incoming_cursor,lookup_cursor} else null end),
  fourth:(if $g.fourth_role!=null then slot($p;$g;$s;(($periods[2]//-1)+1);$periods[3];$g.fourth_role) else null end),
  next_job:successor($p;$r;$g;$s),exhaustion,unresolved_missed,empty_read,discarded,handoff:.role_handoff,third_job:($periods[2]!=null and .reply[$periods[1]+1:$periods[2]+1]==$g.job),
  prebranch_ok:(.reply[:($g.prefix|length)]==$g.prefix),
  winner_post_job:.third_period.state_lookup.winner.form,receipt:.first_role,
  reply,steps:[.steps[:5][]|{index,form,emitted,source,entry,action}]};
($gold[0]|INDEX(.id)) as $refs|($spans[0]|INDEX(.id)) as $sources|
 require(length==($refs|length) and (map(.id)|unique|length)==length;"case census")|
 map(. as $r|$refs[.id] as $g|$sources[.id] as $s|
 require($g!=null and $s!=null and ($g.order=="job_first" or $g.order=="home_first") and $g.gold[-1]==1;"reference join")|
 .baseline.passes as $ps|require((($ps|length)==1 or ($ps|length)==2) and
 .baseline.reply==$ps[-1].reply and $ps[-1].discarded==false and $ps[0].unresolved_missed==(($ps|length)==2) and
 $ps[0].discarded==(($ps|length)==2);"actual retry")|
 {id,mention:$g.mention_order,terminal_wording:$g.terminal_wording,order:$g.order,pair:$g.order_pair,ending:$g.ending,wording:$g.wording,stratum:$g.stratum,
 fourth:($g.fourth_role//"stop"),passes:[$ps[]|phase($r;$g;$s)]})
