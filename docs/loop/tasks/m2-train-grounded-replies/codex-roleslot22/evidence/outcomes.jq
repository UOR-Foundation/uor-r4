def arms:"current","bound","correct","swapped","job","home";
def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def metrics($a;$i):map(.arms[$a][$i])|{n:length,opener:n(.opener_ok),physical_first:n(.slots[0].physical),physical_two:n(.first_two),
 branch:n(.branch_ok),exact:n(.exact),lineage:n(.exact_physical),eos:n(.terminal=="eos"),errors:map(.wrong)|hist};
def summary:[arms as $a|{arm:$a,initial:metrics($a;0),returned:metrics($a;-1),retry:n((.arms[$a]|length)>1),
 gained:n((.arms.current[-1].exact|not) and .arms[$a][-1].exact),lost:n(.arms.current[-1].exact and (.arms[$a][-1].exact|not))}];
def pairs($axis;$factor;$same):
 group_by(.[$axis]) as $groups|if any($groups[]; length!=2 or .[0][$axis]==null or .[0][$factor]==.[1][$factor] or ((.[0].gold==.[1].gold)!=$same)) then error("pair definition "+$axis) else . end|
 [arms as $a|[$groups[]|map(.arms[$a][-1])|{both:all(.[];.exact),opener:all(.[];.opener_ok),first_two:all(.[];.first_two),
 equal_text:(.[0].reply==.[1].reply),equal_opener:(.[0].opening_role==.[1].opening_role),mixed:(.[0].exact!=.[1].exact),
 both_wrong:all(.[];(.exact|not)),same_error:(.[0].wrong==.[1].wrong)}]|
 {arm:$a,n:length,both_exact:n(.both),both_openers:n(.opener),both_two:n(.first_two),same_reply:n(.equal_text),same_opener:n(.equal_opener),one_exact:n(.mixed),neither:n(.both_wrong),identical_error_or_exact:n(.same_error)}];
{overall:summary,mention_pairs:pairs("mention_pair";"mention_first";true),order_pairs:pairs("order_pair";"order";false),
 cells:[group_by([.order,.mention_first])[]|{order:first.order,mention_first:first.mention_first,results:summary}],
 wording:[group_by([.wording,.order,.mention_first])[]|{wording:first.wording,order:first.order,mention_first:first.mention_first,results:summary}],
 by_terminal:[group_by([.order,.owed,.terminal_action])[]|{order:first.order,owed:first.owed,terminal_action:first.terminal_action,results:summary}],
 strata:[group_by(.stratum)[]|{stratum:first.stratum,results:summary}]}
