def hist:group_by(.)|map({value:.[0],n:length});
def compare($a;$b):map(. as $r|.arms[$a][-1] as $x|.arms[$b][-1] as $y|
 {order,owed,terminal_action,id,old:$x.wrong,new:$y.wrong,was:$x.exact,now:$y.exact,
  status: (if $x.exact and $y.exact then "both exact" elif $x.exact then "regressed" elif $y.exact then "recovered"
    elif $x.wrong==$y.wrong then "same error" elif $x.wrong[0]<$y.wrong[0] then "later"
    elif $x.wrong[0]>$y.wrong[0] then "earlier" else "different at same index" end),
  delta:(if $x.wrong!=null and $y.wrong!=null then $y.wrong[0]-$x.wrong[0] else null end)})|
 {from:$a,to:$b,counts:map(.status)|hist,differences:map(select(.delta!=null)|.delta)|hist,
  transitions:map([.order,.owed,.terminal_action,.old,.new])|hist,
  samples:group_by([.order,.owed,.terminal_action,.status])|map(.[0])};
[compare("baseline";"correct"),compare("swapped";"correct"),compare("baseline";"inferred"),compare("correct";"inferred")]
