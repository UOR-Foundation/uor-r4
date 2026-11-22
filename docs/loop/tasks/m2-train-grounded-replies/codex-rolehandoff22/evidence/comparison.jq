def arms:"baseline","eligible","handoff","both","wrong","home","key","badkey";
def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def cols($p):[$p.first.entry,$p.first.period,$p.second.entry,$p.second.period,$p.third.entry,$p.third.period];
def analyze($a;$b):
 map(. as $r|.arms[$a][-1] as $x|.arms[$b][-1] as $y|
 {stratum,order,old_exact:$x.exact,new_exact:$y.exact,changed_reply:($x.reply!=$y.reply),changed_source:(cols($x)!=cols($y)),
  old_home_source:(.order=="home_first" and $x.first.authenticated),new_home_source:(.order=="home_first" and $y.first.authenticated),
  old_two:($x.first.authenticated and $x.second.authenticated),new_two:($y.first.authenticated and $y.second.authenticated),
  old_error:$x.wrong,new_error:$y.wrong})|
 {from:$a,to:$b,changed_reply:n(.changed_reply),changed_span_endpoints:n(.changed_source),
  gains:n((.old_exact|not) and .new_exact),losses:n(.old_exact and (.new_exact|not)),
  gained_first_home:n((.old_home_source|not) and .new_home_source),
  gained_two:n((.old_two|not) and .new_two),gained_first_home_same_reply:n((.old_home_source|not) and .new_home_source and (.changed_reply|not)),
  gained_first_home_same_first_error:n((.old_home_source|not) and .new_home_source and .old_error==.new_error)};
{comparisons:[analyze("baseline";"eligible"),analyze("baseline";"handoff"),analyze("baseline";"both"),
 analyze("eligible";"both"),analyze("handoff";"both"),analyze("wrong";"both"),analyze("both";"key"),analyze("badkey";"key")],
 arms:[arms as $a|{arm:$a,home_first_wrong:(map(select(.order=="home_first")|.arms[$a][-1].wrong)|map(select(.!=null))|hist),
  source_home_then_actual_job:(map(select(.order=="home_first" and .arms[$a][-1].first.authenticated)|.arms[$a][-1]|
    [.first_release_step.emitted,.first_release_step.form,.second.text_role,.second.authenticated])|hist),
  by_terminal:(group_by([.order,.fourth])|map({order:first.order,fourth:first.fourth,n:length,exact:n(.arms[$a][-1].exact)}))}]}
