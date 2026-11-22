def arms:"baseline","neutral","inferred","inverted","job","home","stored";
def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def scores($a):{arm:$a,n:length,token0:n(.arms[$a][-1].opener_ok),
  first_sentence:n(.arms[$a][-1].first.as_requested),first_physical:n(.arms[$a][-1].first.authenticated),
  second_sentence:n(.arms[$a][-1].second.as_requested),second_physical:n(.arms[$a][-1].second.authenticated),
  ordered_text:n(.arms[$a][-1]|.first.as_requested and .second.as_requested),
  ordered_physical:n(.arms[$a][-1]|.first.authenticated and .second.authenticated),
  three_sentences:n(.arms[$a][-1].prebranch_ok),
  exact:n(.arms[$a][-1].exact),first_exact:n(.arms[$a][0].exact),retries:n((.arms[$a]|length)>1),
  terminals:(map(.arms[$a][-1].terminal)|hist),wrong:(map(.arms[$a][-1].wrong)|map(select(.!=null))|hist),
  first_pass_wrong:(map(.arms[$a][0].wrong)|map(select(.!=null))|hist),
  physical_winners:(map([.arms[$a][-1].form,.arms[$a][-1].first_opener])|hist)};
def pairs($a):[group_by(.pair)[]|sort_by(.order)|
 {tokens:map(.arms[$a][-1].first_opener),first:all(.[];.arms[$a][-1].first.authenticated),
  two:all(.[];.arms[$a][-1]|.first.authenticated and .second.authenticated),exact:all(.[];.arms[$a][-1].exact)}]|
 {arm:$a,n:length,desired:n(.tokens==[617,2997]),reversed:n(.tokens==[2997,617]),
  first_physical:n(.first),both_physical:n(.two),both_exact:n(.exact)};
def changes($from;$to):map(.arms[$from][-1] as $x|.arms[$to][-1] as $y|
 if $x.exact and $y.exact then "both exact" elif $x.exact then "regressed"
 elif $y.exact then "recovered" elif $x.wrong==$y.wrong then "same error"
 elif $x.wrong[0]<$y.wrong[0] then "later" elif $x.wrong[0]>$y.wrong[0] then "earlier" else "different token at same offset" end)|hist;
def report:{scores:[arms as $a|scores($a)],movement:changes("baseline";"inferred")};
def paired:report+{pairs:[arms as $a|pairs($a)]};
{overall:paired,strata:(group_by(.stratum)|map({stratum:first.stratum}+paired)),
 mentions:(group_by(.mention)|map({mention:first.mention}+paired)),orders:(group_by(.order)|map({order:first.order}+report)),
 endings:(group_by(.ending)|map({ending:first.ending}+paired)),
 wordings:(group_by([.stratum,.wording])|map({wording:first.wording,stratum:first.stratum}+paired))}
