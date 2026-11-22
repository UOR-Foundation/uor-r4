def hist: group_by(.)|map({value:.[0],n:length});
def position($p):
 if $p.first_wrong==null then "exact"
 elif $p.decision_index==null then "boundary_absent"
 elif $p.first_wrong.index<$p.decision_index then "before_target"
 elif $p.first_wrong.index==$p.decision_index then "at_target"
 elif $p.first_wrong.index<$p.repeat_period_index then "later_in_value"
 elif $p.first_wrong.index==$p.repeat_period_index then "period"
 else "after_period" end;
group_by(.ending)|map({ending:.[0].ending,conditions:[(0,-1) as $p|
 {pass:(if $p==0 then "first" else "returned" end),shifts:([.[]|
  .native[$p] as $n|.advance[$p] as $a|{native:position($n),advance:position($a),
  relative_after_advance:(if $a.first_wrong==null or $a.decision_index==null then null else $a.first_wrong.index-$a.decision_index end),
  expected:$a.first_wrong.expected,actual:$a.first_wrong.actual}]|hist)}]})
