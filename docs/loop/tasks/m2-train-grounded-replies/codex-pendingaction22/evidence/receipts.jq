def hist:group_by(.)|map({value:.[0],n:length});
def arms:"none","job","correct","swapped","inferred";
def trace($a;$i):
 map(. as $r|.arms[$a][$i] as $p|$p.pending as $t|$t.opportunity as $o|$t.repeated_period as $z|$t.terminal as $l|
 {id,order,owed,terminal_action,repeat_wording,wording,exact:$p.exact,two:$p.first_two,has:($o!=null),
  usedbit:$t.bit,inference:$t.inference.status,positive_negative_abstain:(if $t.bit==true then "job" elif $t.bit==false then "none" else "abstained" end),
  matches:($t.bit==$r.owed),status:$t.status,branch:$o.branch,actual_order:$o.order,
  addressed_second:($o!=null and $p.first_two and $o.index==$p.second_release and $o.second_period.index==$p.slots[1].end and
       $p.slots[1].observed[-1]==$o.second_period.source),
  second_at:$o.index,repeat_at:$z.index,rep_src:$z.source,repeated_trace:($z!=null),
  repeated_physical:($p.third_job.physical and $p.third_job.end==$z.index and $p.third_job.observed[-1]==$z.source),
  span_n:($t.reads|length),read_opening:$t.opening.consumed,lookup_at:$l.index,bank:$p.terminal_lookup.index,terminal_token:$l.token,
  terminal_verified:($l!=null and $l.index==$p.terminal_lookup.index and $l.token==$p.reply[$l.index] and $l.token!=null),
  at_second:($l!=null and $o!=null and $l.index==$o.index),at_repeat:($l!=null and $z!=null and $l.index==$z.index+1),
  inference_trace:$t.inference,control_same_as:
   (if $a!="inferred" then null elif $t.bit==null then "baseline" elif $t.bit then "job" else "none" end)} )|
 {arm:$a,phase:(if $i==0 then "initial" else "returned" end),
  cells:[group_by([.order,.owed,.terminal_action])[]|{order:first.order,owed:first.owed,terminal:first.terminal_action,n:length,
    bits:map([.positive_negative_abstain,.matches])|hist,gate:map([.actual_order,.has,.two,.addressed_second,.branch])|hist,
    repeated:map([.read_opening,.repeated_trace,.repeated_physical])|hist,
    consumption:map([.at_second,.at_repeat,.terminal_verified,.terminal_token,.exact])|hist}],
  inference_wording:[group_by([.repeat_wording,.owed])[]|{repeat_wording:first.repeat_wording,owed:first.owed,n:length,
    outcomes:map([.positive_negative_abstain,.inference,.matches])|hist}],
  examples:group_by([.order,.owed,.terminal_action,.branch,.exact,.inference])|map(.[0])};
[arms as $a|(0,-1) as $i|trace($a;$i)]
