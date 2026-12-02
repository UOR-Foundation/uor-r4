def arms:"baseline","eligible","handoff","both","wrong","home","key","badkey";
def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def m($a):
 {arm:$a,n:length,opener:n(.arms[$a][-1].opener_ok),first_text:n(.arms[$a][-1].first.as_requested),
  first_physical:n(.arms[$a][-1].first.authenticated),
  second_opener_after_first:n(. as $row|.arms[$a][-1]|.first.authenticated and .first_release_step.emitted==(if $row.order=="job_first" then 617 else 2997 end)),
  two_text:n(.arms[$a][-1]|.first.as_requested and .second.as_requested),
  two_physical:n(.arms[$a][-1]|.first.authenticated and .second.authenticated),
  three_text:n(.arms[$a][-1].prebranch_ok),
  three_physical:n(.arms[$a][-1]|.first.authenticated and .second.authenticated and .third.authenticated),
  exact_all_sources:n(.arms[$a][-1]|.exact and .first.authenticated and .second.authenticated and .third.authenticated and (.fourth==null or .fourth.authenticated)),
  exact:n(.arms[$a][-1].exact),first_exact:n(.arms[$a][0].exact),retries:n((.arms[$a]|length)>1),
  terminals:(map(.arms[$a][-1].terminal)|hist),wrong:(map(.arms[$a][-1].wrong)|map(select(.!=null))|hist),
  first_pass_wrong:(map(.arms[$a][0].wrong)|map(select(.!=null))|hist)};
def pairs($a):[group_by(.pair)[]|sort_by(.order)|
 {starts:map(.arms[$a][-1].first_opener),first:all(.[];.arms[$a][-1].first.authenticated),
  two:all(.[];.arms[$a][-1]|.first.authenticated and .second.authenticated),both_exact:all(.[];.arms[$a][-1].exact)}]|
 {arm:$a,n:length,directed:n(.starts==[617,2997]),reversed:n(.starts==[2997,617]),first:n(.first),two:n(.two),both_exact:n(.both_exact)};
def move($a;$b):map(.arms[$a][-1] as $x|.arms[$b][-1] as $y|
 if $x.exact and $y.exact then "both exact" elif $x.exact then "regressed" elif $y.exact then "recovered"
 elif $x.wrong==$y.wrong then "same error" elif $x.wrong[0]<$y.wrong[0] then "later"
 elif $x.wrong[0]>$y.wrong[0] then "earlier" else "changed token at same offset" end)|hist;
def report:{metrics:[arms as $a|m($a)],movement:[("baseline","eligible","handoff","wrong") as $a|{from:$a,to:"both",change:move($a;"both")}]};
def paired:report+{pairs:[arms as $a|pairs($a)]};
{overall:paired,strata:(group_by(.stratum)|map({stratum:first.stratum}+paired)),
 order:(group_by(.order)|map({order:first.order}+report)),
 ending:(group_by(.ending)|map({ending:first.ending}+paired)),
 terminal:(group_by([.order,.fourth])|map({order:first.order,fourth:first.fourth}+report)),
 wording:(group_by([.stratum,.wording])|map({stratum:first.stratum,wording:first.wording}+paired))}
