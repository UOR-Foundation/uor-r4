def treatments:"clause","unsigned","global","bound","disabled","correct","swapped";
def n(f): map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def mismatch:if .first_wrong then [.first_wrong.offset,.first_wrong.expected,.first_wrong.emitted] else null end;
def stats($a):
 {arm:$a,n:length,first_exact:n(.arms[$a][0].exact),returned_exact:n(.arms[$a][-1].exact),
  retries:n((.arms[$a]|length)>1),eos:n(.arms[$a][-1].terminal=="eos"),reach:n(.arms[$a][-1].boundary!=null),
  states:(map([.intent,.arms[$a][-1].vote.written])|hist),
  consumed:(map([.intent,.arms[$a][-1].vote.used])|hist),
  exact_stop:n(.intent=="stop" and .arms[$a][-1].exact),
  exact_continue:n(.intent=="continue" and .arms[$a][-1].exact),
  positive_stop:n(.intent=="stop" and .arms[$a][-1].vote.written=="stop"),
  false_stop:n(.intent=="continue" and .arms[$a][-1].vote.written=="stop"),
  abstained_stop:n(.intent=="stop" and .arms[$a][-1].exact and .arms[$a][-1].vote.written=="abstain"),
  relative_wrong:(map(.arms[$a][-1]|select(.first_wrong)|[.first_wrong.offset-.boundary,.first_wrong.expected,.first_wrong.emitted])|hist),
  first_wrong:(map(.arms[$a][0]|mismatch)|map(select(.!=null))|hist),
  returned_wrong:(map(.arms[$a][-1]|mismatch)|map(select(.!=null))|hist)};
def pairs($a):
 [group_by(.pair)[]|sort_by(.intent)|[.[1],.[0]]|
   {rows:map(.arms[$a][-1].vote.winner),states:map(.arms[$a][-1].vote.written),both:all(.[];.arms[$a][-1].exact)}] |
 {arm:$a,n:length,directed:n(.rows==[1223,1553]),reversed:n(.rows==[1553,1223]),
  positive_both:n(.rows==[1223,1553] and .states==["stop","home"]),both_exact:n(.both),physical_rows:(map(.rows)|hist)};
def movement($from;$to):
 map(.arms[$from][-1] as $b|.arms[$to][-1] as $x|
   if $x.exact and $b.exact then "remained exact" elif $b.exact then "regressed" elif $x.exact then "recovered"
   elif ($x|mismatch)==($b|mismatch) then "same error" elif $x.first_wrong.offset>$b.first_wrong.offset then "later"
   elif $x.first_wrong.offset<$b.first_wrong.offset then "earlier" else "changed at same offset" end)|hist;
def transition($from;$to):
 {from:$from,to:$to,movement:movement($from;$to),physical_changes:n(.arms[$from][-1].vote.winner!=.arms[$to][-1].vote.winner),
  gains_positive_stop:n(.intent=="stop" and .arms[$from][-1].vote.written!="stop" and .arms[$to][-1].vote.written=="stop"),
  gained_stop_from_exact_abstention:n(.intent=="stop" and .arms[$from][-1].exact and .arms[$from][-1].vote.written=="abstain" and .arms[$to][-1].vote.written=="stop"),
  losses_positive_stop:n(.intent=="stop" and .arms[$from][-1].vote.written=="stop" and .arms[$to][-1].vote.written!="stop")};
def report:{metrics:[treatments as $a|stats($a)],pairs:[treatments as $a|pairs($a)],transitions:[
 transition("clause";"bound"),transition("unsigned";"bound"),transition("global";"bound")]};
{overall:report,by_ending:(group_by(.ending)|map({ending:first.ending}+report)),by_wording:(group_by(.wording)|map({wording:first.wording}+report))}
