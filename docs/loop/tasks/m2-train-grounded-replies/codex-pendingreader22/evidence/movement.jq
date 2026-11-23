def hist:group_by(.)|map({value:.[0],n:length});
def cause($p):
 if $p.exact then "exact" elif ($p.opener_ok|not) then "opening"
 elif ($p.first_two|not) then "first two / source" elif ($p.branch_ok|not) then "after second period"
 elif $p.terminal_detail!=null and $p.terminal_detail.next[0].emitted==617 and $p.wrong[0]==$p.terminal_detail.index+1 and $p.wrong[1:]==[2097,null]
 then "exhausted after terminal home opener" else "later output" end;
def changes($a;$b):
 map(.arms[$a][-1] as $x|.arms[$b][-1] as $y|
 {id,family:.repeat_wording,variant,order,owed,terminal_action,from:$x.wrong,to:$y.wrong,
  stage_from:cause($x),stage_to:cause($y),was_exact:$x.exact,now_exact:$y.exact,bit:$x.pending.bit,
  change:(if $x.exact and $y.exact then "both exact" elif $x.exact then "lost" elif $y.exact then "recovered"
   elif $x.wrong==$y.wrong then "same error" elif $x.wrong[0]<$y.wrong[0] then "later"
   elif $x.wrong[0]>$y.wrong[0] then "earlier" else "different token" end)})|
 {from:$a,to:$b,moves:map(.change)|hist,stages:map([.stage_from,.stage_to])|hist,
  offsets:map([.from,.to])|hist,by_family:[group_by(.family)[]|{family:first.family,moves:map(.change)|hist,stages:map([.stage_from,.stage_to])|hist}],
  examples:group_by([.family,.stage_from,.stage_to,.owed,.order])|map(first)};
[changes("native";"reader"),changes("reader";"correct"),changes("native";"correct"),changes("native";"swapped"),changes("swapped";"correct")]
