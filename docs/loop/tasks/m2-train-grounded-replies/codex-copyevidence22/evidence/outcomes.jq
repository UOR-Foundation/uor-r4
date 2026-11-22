def count_if(cond):map(select(cond))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def stats($a):
 {arm:$a,rows:length,retry:count_if(.arms[$a].retry),
  exact_first:count_if(.arms[$a].passes[0].exact),exact_returned:count_if(.arms[$a].passes[-1].exact),
  eos_first:count_if(.arms[$a].passes[0].terminal=="eos"),eos_returned:count_if(.arms[$a].passes[-1].terminal=="eos"),
  pairs_first:(group_by(.pair)|count_if(length==2 and all(.[];.arms[$a].passes[0].exact))),
  pairs_returned:(group_by(.pair)|count_if(length==2 and all(.[];.arms[$a].passes[-1].exact))),
  wrong_first:([.[]|.arms[$a].passes[0].error|select(.)]|hist),
  wrong_returned:([.[]|.arms[$a].passes[-1].error|select(.)]|hist),
  unresolved_first:([.[]|.arms[$a].passes[0].unresolved]|hist),
  earliest:([.[]|.arms[$a].passes[0].first_unresolved|select(.)|[.form,.action,.entry]]|hist),
  accounted:([.[]|.arms[$a].passes[0].accounted[]|[.action,.resolution]]|hist)};
def table:[("prior","baseline","entry","advance","both","wrong","stale") as $a|stats($a)];
{overall:table,endings:(group_by(.ending)|map({ending:.[0].ending,arms:table})),
  intents:(group_by([.intent,.ending])|map({intent:.[0].intent,ending:.[0].ending,arms:table}))}
