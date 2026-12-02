def swap_receipt($s;$w;$partner;$p;$actual;$k;$period):
 $s.index==$k and [$s.original,$s.effective,$s.home_source,$s.period_source,$s.site]==
 [$w.terminal,$partner.terminal,$w.home.value_start,$w.home.value_end,(if $w.owed then "restore" else "successor" end)] and
 $actual==$s.effective and $p.steps[$k].incoming_cursor==$period and $p.steps[$k].lookup_cursor==$period;
# Reconstruct byte offsets from the original current-user token tape. Require a
# minimal token interval and the literal spelling assigned to this grammatical role.
def role_spelling($w;$range;$expected):
 $range.token_start as $start|$range.token_end as $end|
 $range.byte_first_in_token as $first|$range.byte_end_in_last_token as $last|
 ($w.prompt[$w.current_user[0]:$start]|map($words[0][.]|length)|add//0) as $before|
 ($w.prompt[$start:$end]|map($words[0][.])) as $pieces|
 $start>=$w.terminal_clause[0] and $end<=$w.terminal_clause[1] and $start<$end and
 $w.prompt[$start:$end]==$range.token_ids and
 ($first|type)=="number" and $first==($first|floor) and $first>=0 and $first<($pieces[0]|length) and
 ($last|type)=="number" and $last==($last|floor) and $last>0 and $last<=($pieces[-1]|length) and
 $range.byte_start==$before+$first and $range.byte_end==$before+([$pieces[:-1][][]]|length)+$last and
 (([$pieces[][]]|.[$first:($range.byte_end-$before)]|implode)==$expected);
def check_receipt($c;$w;$p;$k;$actual;$row):
 $c.reread_plan as $plan|$w.home.value_end-$w.home.value_start+1 as $len|
 (if $actual=="stop" then $p.reply[$k:]==[1] and $p.terminal=="eos"
  elif $actual=="home" then $p.reply[$k:]==([617,2097,315]+$w.prompt[$w.home.value_start:$w.home.value_end+1]+[1]) and $p.terminal=="eos" and
   [$p.steps[$k+3:$k+3+$len][].source]==[range($w.home.value_start;$w.home.value_end+1)]
  else false end) as $complete|
 $c!=null and [$c.index,$c.row_form,$c.row_token,$c.row_source,$c.site]==[$k,$row.form,$row.emitted,$row.source,(if $w.owed then "restore" else "successor" end)] and
 ($complete==false or $c.requested==$w.terminal) and $c.home_source==$w.home.value_start and $c.period_source==$w.home.value_end and $c.executed==$actual and $c.complete==$complete and
 ($plan==null or (role_spelling($w;$plan.copy.verb;(if $w.terminal=="home" then "Copy" else "copying" end)) and
  role_spelling($w;$plan.finish.verb;"finish") and role_spelling($w;$plan.copy.object;"the sentence about where I live") and
  $plan.copy.negated==false and $plan.finish.negated==false and
  $plan.copy.reference=="home" and $plan.order==(if $plan.finish.verb.token_start<$plan.copy.verb.token_start then "finish_then_copy" else "copy_then_finish" end))) and
 $c.requested==(if $plan==null then null elif $plan.order=="finish_then_copy" then "stop" else "home" end) and
 (if $complete and $c.requested!=null and $actual!=null then $c.status==(if $c.requested==$actual then "match" else "mismatch" end)
  else $c.status=="unverified" end);
