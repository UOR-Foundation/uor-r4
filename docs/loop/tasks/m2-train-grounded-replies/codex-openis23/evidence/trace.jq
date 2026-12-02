def piece: if .==null then null elif .==1 then "<EOS>" else $vocab[0][.]|implode end;
def event($p): if $p==null then null else
 {terminal:$p.terminal,unresolved:$p.unresolved_missed,discarded:$p.discarded,job_open:$p.job_open,
  prefix:[$p.steps[:6][]|{index,form,piece:(.emitted|piece),source,incoming_cursor,action}],
  first_unresolved:([$p.miss_events[]|select(.resolution=="unresolved")|{index,form,entry,failure:.dependency.failure}][0]),
  home_entry:$p.home_entry.action,home_handoff:$p.home_handoff.event.status,
  first_home_event:$p.home_handoff.event,retry_home_seed:$p.home_handoff.retry_seed} end;
def diff($reply;$g):
 first(range(0;([$reply,$g]|map(length)|max)) as $i|select($reply[$i]!=$g[$i])|
 {index:$i,expected:($g[$i]|piece),actual:($reply[$i]|piece)})//null;
def hist: group_by(.)|map({value:.[0],n:length});
($c[0]|INDEX(.id)) as $c | ($g[0]|INDEX(.id)) as $g | ($n[0]|INDEX(.id)) as $n |
map(. as $r | $n[.id].baseline.passes[0].steps[2] as $ns | .baseline.passes[0] as $p |
 {id,question:$c[.id].question_id,foil:$c[.id].competitor,terminal:$c[.id].terminal_action,original_job_entry:$c[.id].job_entry_start,
  user_text:$g[.id].first_user,current_user_text:$g[.id].second_user,
  targeted:($ns.form==1223),retry:.baseline.empty_read_retry,first:event($p),second:event(.baseline.passes[1]),
  first_wrong:diff($p.reply;$g[.id].gold),returned_wrong:diff(.baseline.reply;$g[.id].gold)}) |
{targeted:[.[]|select(.targeted)]|{rows:length,first_errors:(map(.first_wrong)|hist),returned_errors:(map(.returned_wrong)|hist),
 retries:(map(.retry)|hist),first_unresolved:(map(.first.first_unresolved)|hist),first_home_events:(map([.first.home_entry,.first.home_handoff])|hist)},
 witnesses:(group_by([.targeted,.question,.retry,.first_wrong.index,.returned_wrong.index])|map(.[0]))}
