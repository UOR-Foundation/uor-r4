def hist:group_by(.)|map({value:.[0],n:length});
def cmp($a;$b):map(. as $r|.arms[$a][-1] as $x|.arms[$b][-1] as $y|
 {id,order,mention_first,wording,owed,terminal_action,from:$x.wrong,to:$y.wrong,
 change:(if $x.exact and $y.exact then "both exact" elif $x.exact then "regressed" elif $y.exact then "recovered" elif $x.wrong==$y.wrong then "unchanged"
 elif $x.wrong[0]<$y.wrong[0] then "later" elif $x.wrong[0]>$y.wrong[0] then "earlier" else "different token" end),
 old_step:$x.wrong_step,new_step:$y.wrong_step})|
 {from:$a,to:$b,counts:map(.change)|hist,errors:map([.from,.to])|hist,groups:group_by([.order,.mention_first])|map({order:first.order,mention:first.mention_first,counts:map(.change)|hist}),
 examples:group_by([.change,.order,.mention_first,.owed,.terminal_action])|map(.[0])};
[cmp("current";"bound"),cmp("current";"correct"),cmp("swapped";"correct"),cmp("bound";"correct")]
