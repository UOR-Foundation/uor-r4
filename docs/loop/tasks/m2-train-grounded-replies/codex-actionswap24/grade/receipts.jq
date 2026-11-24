def swap_receipt($s;$w;$partner;$p;$actual;$k;$period):
 $s.index==$k and [$s.original,$s.effective,$s.home_source,$s.period_source,$s.site]==
 [$w.terminal,$partner.terminal,$w.home.value_start,$w.home.value_end,(if $w.owed then "restore" else "successor" end)] and
 $actual==$s.effective and $p.steps[$k].incoming_cursor==$period and $p.steps[$k].lookup_cursor==$period;
def source_word($w;$range):
 $range.token_start>=$w.terminal_clause[0] and $range.token_end<=$w.terminal_clause[1] and $range.token_start<$range.token_end and
 $w.prompt[$range.token_start:$range.token_end]==$range.token_ids;
def check_receipt($c;$w;$p;$k;$actual;$row):
 $c.reread_plan as $plan|$w.home.value_end-$w.home.value_start+1 as $len|
 (if $actual=="stop" then $p.reply[$k:]==[1] and $p.terminal=="eos"
  elif $actual=="home" then $p.reply[$k:]==([617,2097,315]+$w.prompt[$w.home.value_start:$w.home.value_end+1]+[1]) and $p.terminal=="eos" and
   [$p.steps[$k+3:$k+3+$len][].source]==[range($w.home.value_start;$w.home.value_end+1)]
  else false end) as $complete|
 $c!=null and [$c.index,$c.row_form,$c.row_token,$c.row_source,$c.site]==[$k,$row.form,$row.emitted,$row.source,(if $w.owed then "restore" else "successor" end)] and
 $c.home_source==$w.home.value_start and $c.period_source==$w.home.value_end and $c.executed==$actual and $c.complete==$complete and
 ($plan==null or (source_word($w;$plan.copy.verb) and source_word($w;$plan.finish.verb) and source_word($w;$plan.copy.object) and
  $plan.copy.reference=="home" and $plan.order==(if $plan.finish.verb.token_start<$plan.copy.verb.token_start then "finish_then_copy" else "copy_then_finish" end))) and
 $c.requested==(if $plan==null then null elif $plan.order=="finish_then_copy" then "stop" else "home" end) and
 (if $complete and $c.requested!=null and $actual!=null then $c.status==(if $c.requested==$actual then "match" else "mismatch" end)
  else $c.status=="unverified" end);
