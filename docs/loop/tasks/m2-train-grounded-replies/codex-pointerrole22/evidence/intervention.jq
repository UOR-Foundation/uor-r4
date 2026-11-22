def req($ok;$s): if $ok then . else error($s) end;
def inspect($row;$b;$t;$q;$s):
 $b.form_order.event as $before | $t.form_order.event as $after |
 if $after==null then {reached:false} else
  $after.decision.index as $i | ($row.prompt|length) as $start | $t.steps[$i] as $step |
  $after.winner as $winner | $before.winner as $native_winner |
  req($before!=null and $before.decision==$after.decision and $i==$t.home_span.release_index+1 and
   $b.steps[:$i]==$t.steps[:$i] and $b.assistant_next==$t.assistant_next and $b.home_handoff==$t.home_handoff and
   $b.home_span==$t.home_span and $b.home_release_lookup==$t.home_release_lookup and
   $t.reply[$i-1]==2997;"upstream prefix/cursor drift") |
  req($after.user_span==[$q.question_start,$q.question_end];"question boundary mismatch") |
  req(($winner==null or ($winner.token==$step.emitted and $winner.entry==$step.entry and
   $winner.source==$step.source and (if $winner.source!=null then
   ($row.prompt+$t.reply[:$i])[$winner.source]==$step.emitted else true end)));"winner/actual mismatch") |
  [$after.rows[]|. as $r|.blocked_slots[] as $slot|$r.prior[]|select(.slot==$slot)] as $excluded |
  req(all($excluded[];.source>=$q.question_start and .source<$q.question_end and .entry[0]==2);"blocked non-question address") |
  if $winner.source!=null and $winner.source>=$start then
   req($winner.source==$start+1 and $t.reply[0]==$t.reply[$i-1] and
   ($t.reply[:$i]|index(16))>1 and $t.reply[1]==$step.emitted;"assistant winner did not physically read original sentence")
  else . end |
  {reached:true,index:$i,native:$native_winner,winner:$winner,ending_address:$s.terminal_address,
   actual:$step.emitted,source:$step.source,question_span:$after.user_span,first_sentence:$after.assistant_sentence,
   assistant_source:$after.assistant_address,back:$after.assistant_back,in_family:$after.assistant_in_trained_family,
   blocked:($excluded|map({token,source,entry,slot,right,wrong})),bound:[$after.rows[].bound_slot|select(.!=null)]}
 end;
($base[0]|INDEX(.id)) as $native | ($questions[0]|INDEX(.id)) as $q | ($spans[0]|INDEX(.id)) as $s |
map(. as $row | $native[.id] as $n | req($n.prompt==$row.prompt;"different prompts") |
 {id,retry:.baseline.empty_read_retry,compared:[.baseline.passes[] | . as $t |
 ([$n.baseline.passes[]|select(.empty_read==$t.empty_read)]|first) as $b |
 if $b==null then {new_pass:true} else inspect($row;$b;$t;$q[$row.id];$s[$row.id]) end]})
