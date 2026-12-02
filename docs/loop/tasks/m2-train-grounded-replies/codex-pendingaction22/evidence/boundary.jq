def hist:group_by(.)|map({value:.[0],n:length});
def arms:"baseline","correct","swapped","inferred","none","job";
def read($a;$i):
 map(. as $r|.arms[$a][$i] as $p|select($p.first_two)|
 ($p.second_release) as $after_two|
 (if $r.owed then (if $p.third_job.physical then $p.third_job.end+1 else null end) else $after_two end) as $due|
 ($p.terminal_lookup.index) as $at|
 {id,order,owed,terminal_action,exact:$p.exact,wrong:$p.wrong,
  due:$due,terminal_lookup:$at,terminal_index_relative_to_second:(if $at==null then null else $at-$after_two end),
  timing:(if $at==null then "no recorded bank lookup" elif $at==$due then "at requested release"
      elif $r.owed and $at==$after_two then "one sentence early"
      elif $due==null then "requested release unreached" else "other index" end),
  did_repeat:$p.third_job.physical,first_after_two:$p.after_two.emitted,
  expected:$p.branch_expected,branch:$p.branch_ok,terminal_winner:$p.terminal_lookup.winner,
  action_trace:$p.pending,token_at_due:(if $due==null then null else $p.reply[$due] end),
  next_expected:(if .terminal_action=="home" then 617 else 1 end),
  token_after_correct_terminal_at_due:(if $due!=null then $p.reply[$due+1] else null end)})|
 {arm:$a,phase:(if $i==0 then "initial" else "returned" end),n:length,
  cells:[group_by([.order,.owed,.terminal_action])[]|{order:first.order,owed:first.owed,terminal:first.terminal_action,n:length,
   after_second:map([.expected,.first_after_two,.branch,.did_repeat])|hist,
   lookup:map([.timing,.terminal_winner])|hist,at_due:map([.next_expected,.token_at_due,.exact])|hist}],
  examples:group_by([.order,.owed,.terminal_action,.timing,.exact])|map(.[0]|del(.action_trace))};
[arms as $a|(0,-1) as $i|read($a;$i)]
