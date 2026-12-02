def n(f):map(select(f))|length;
def frequencies:group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
def failidx:if .ret.exact then null else .ret.wrong.i end;
def shift($from;$to):
 [$from[]|select(.reached and .answerable)|. as $a|$to[.id] as $b|
 {id,req:.request,result:(if $a.ret.exact and $b.ret.exact then "both exact"
    elif $a.ret.exact then "lost exact" elif $b.ret.exact then "new exact"
    elif ($a|failidx)==null or ($b|failidx)==null then "physical only"
    elif ($a|failidx)<($b|failidx) then "later first divergence" elif ($a|failidx)>($b|failidx) then "earlier first divergence"
    else "same first divergence offset" end)}]|map(.result)|frequencies;
($ss[0]|INDEX(.id)) as $both|($si[0]|INDEX(.id)) as $role|($is[0]|INDEX(.id)) as $src|($ii[0]|INDEX(.id)) as $none|
{fix_role_alone:shift($none;$role),fix_source_alone:shift($none;$src),fix_both:shift($none;$both),
 stock_vs_blind:([$none[]|select(.answerable and .reached)|{stock:.stock_literal,candidate:.ret.literal}]|frequencies),
 role_from_ordinary_by_wording:([$none[]|select(.reached)]|group_by([.conditions.question_family,.request])|map({q:.[0].conditions.question_family,role:.[0].request,n:length,right:n(.role_grade=="correct"),wrong:n(.role_grade=="wrong"),unread:n(.role_grade=="unread")})),
 source_given_gold_role:([$role[]|select(.answerable and .reached)]|group_by([.conditions.declaration_family,.request])|map({d:.[0].conditions.declaration_family,role:.[0].request,n:length,exact:n(.binding=="exact"),missing:n(.binding=="missing_span"),selected:(map(.binding)|frequencies)})),
 pair_flips:([$none[]|select(.reached)]|group_by(.pair)|map({n:length,choices:(sort_by(.request)|map(.role)),both_physical:all(.[];.ret.exact)})|
 {n:length,correct:n(.choices==["home","job"]),reversed:n(.choices==["job","home"]),both_exact:n(.both_physical)}),
 correct_absence:([$none[]|select(.reached and (.answerable|not))]|{n:length,correct:n(.confirmed_absence),withheld:n(.safe_absence),emitted_content:n(.missing_content)})}
