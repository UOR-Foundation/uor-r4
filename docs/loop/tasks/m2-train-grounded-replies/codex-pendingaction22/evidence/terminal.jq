def hist:group_by(.)|map({value:.[0],n:length});
def metrics($a;$i): map(. as $r|.arms[$a][$i] as $p|$p.terminal_detail as $t|select($p.first_two and $t!=null)|
 (2+(if $r.owed then 1 else 0 end)) as $due|
 {id,order,owed,terminal_action,ending,exact:$p.exact,terminal:$p.terminal,
  due:($t.n_periods==$due and ($r.owed==false or $p.third_job.physical)),
  index:$t.index,offset_after_bank:(if $p.wrong==null then null else $p.wrong[0]-$t.index end),wrong:$p.wrong,
  before:$t.n_periods,desired:$due,next:($t.next|map(.emitted)),bank:$p.terminal_lookup,
  actual_next:$t.next,gate:$t.gate,exhaustion:$t.exhaustion,copy_start:$t.copy_start,copy_stop:$t.copy_stop,finish:$t.finish})|
 {arm:$a,phase:(if $i==0 then "initial" else "returned" end),cells:[group_by([.order,.owed,.terminal_action])[]|
 {order:first.order,owed:first.owed,terminal_action:first.terminal_action,n:length,
 sequence:map([.due,.offset_after_bank,.wrong[1],.wrong[2],.terminal,.exact])|hist,
 home_gate:map([.gate.opener_matched,.gate.status,.copy_stop])|hist}],
 examples:group_by([.order,.owed,.terminal_action,.exact,.offset_after_bank])|map(.[0])};
[("baseline","correct","swapped","inferred") as $a|(0,-1) as $i|metrics($a;$i)]
