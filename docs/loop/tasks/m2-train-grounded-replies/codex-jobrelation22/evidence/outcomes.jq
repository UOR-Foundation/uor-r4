def arms:"baseline","veto","source","wrong";
def total(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def phase($a;$i):
 map(.arms[$a][$i])|
 {n:length,opener:total(.opener_ok),physical_first:total(.first.authenticated),
 physical_two:total(.first.authenticated and .second.authenticated),
 physical_three:total(.first.authenticated and .second.authenticated and .third.authenticated),
 exact:total(.exact),exact_sources:total(.exact and .first.authenticated and .second.authenticated and .third.authenticated and (.fourth==null or .fourth.authenticated)),
 terminal:(map(.terminal)|hist),errors:(map(.wrong)|hist),
 saved_openings:total(.next_job!=null),second_job_opener:total(.next_job.full_opening),
 second_job_relation_to_period:total(.next_job.full_relation_to_period),
 next_after_sourced_job:(map(select(.next_job.full_relation_to_period)|[.next_job.after_job.emitted,.next_job.after_job.source,.next_job.after_job.form])|hist)};
def metrics:[arms as $a|{arm:$a,initial:phase($a;0),returned:phase($a;-1),
 retries:total((.arms[$a]|length)>1),
 paired_exact:([group_by(.pair)[]|select(length==2 and all(.[];.arms[$a][-1].exact))]|length),
 changed_exact:(map([.arms.baseline[-1].exact,.arms[$a][-1].exact])|hist)}];
{all:metrics,order:[group_by(.order)[]|{order:first.order,metrics:metrics}],
 wording:[group_by([.wording,.order])[]|{wording:first.wording,order:first.order,metrics:metrics}],
 ending:[group_by([.ending,.fourth,.order])[]|{ending:first.ending,fourth:first.fourth,order:first.order,metrics:metrics}]}
