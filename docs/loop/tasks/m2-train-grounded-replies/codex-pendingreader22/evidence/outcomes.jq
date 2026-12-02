def hist:group_by(.)|map({value:.[0],n:length});
def count(f):map(select(f))|length;
def grade($arm;$i):map(.arms[$arm][$i])|{n:length,opener:count(.opener_ok),physical_two:count(.first_two),
 opportunity:count(.pending.opportunity!=null),branch:count(.branch_ok),exact:count(.exact),physical_exact:count(.exact_physical),
 eos:count(.terminal=="eos"),errors:map(.wrong)|hist};
def grades:[("native","reader","correct","swapped","force_true","force_false") as $a|
 {arm:$a,initial:grade($a;0),returned:grade($a;-1),retried:count((.arms[$a]|length)>1),
 gains:count((.arms.native[-1].exact|not) and .arms[$a][-1].exact),losses:count(.arms.native[-1].exact and (.arms[$a][-1].exact|not))}];
def pair_stats($g):[("native","reader","correct","swapped") as $a|$g|map(map(.arms[$a][-1]))|
 {arm:$a,n:length,all_exact:count(all(.[];.exact)),all_branch:count(all(.[];.branch_ok)),all_two:count(all(.[];.first_two)),
 any_exact:count(any(.[];.exact)),same_reply:count((map(.reply)|unique|length)==1)}];
(group_by(.repeat_pair)) as $pairs|(group_by(.wording_group)) as $variants|
if any($pairs[];length!=2 or first.repeat_pair==null or (map(.owed)|unique|length)!=2 or (map([.order,.repeat_wording,.variant,.terminal_action,.ending])|unique|length)!=1)
 or any($variants[];length!=8 or first.wording_group==null or (map([.repeat_wording,.variant])|unique|length)!=8 or (map([.gold,.order,.owed,.terminal_action,.ending])|unique|length)!=1)
 then error("matched factor census") else . end|
{overall:grades,intent_pairs:pair_stats($pairs),variant_twins:pair_stats(group_by(.variant_pair)),wording_groups:pair_stats($variants),
 by_wording:[group_by(.repeat_wording)[]|{family:first.repeat_wording,results:grades}],
 by_variant:[group_by([.repeat_wording,.variant])[]|{family:first.repeat_wording,variant:first.variant,results:grades}],
 by_action:[group_by([.order,.owed,.terminal_action])[]|{order:first.order,owed:first.owed,terminal:first.terminal_action,results:grades}],
 by_intent:[group_by([.repeat_wording,.owed])[]|{family:first.repeat_wording,owed:first.owed,results:grades}]}
