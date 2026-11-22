def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def physical: {reply,terminal,form_step,is_source,entry,old_entry,old_advances,copy_mode,physical_reads,release};
def key: {index,form,form_index,tier,rank,slot,entry,reason,action,emitted,source};
def deltas($base;$arm):
  [$base.events[]|select(.resolution=="unresolved")|key] as $old|
  [$arm.events[]|select(.resolution=="unresolved")|key] as $left|
  $old-$left;
def stats($a):
 {arm:$a,rows:length,retries:n((.[$a]|length)>1),first_exact:n(.[$a][0].exact),retained_exact:n(.[$a][-1].exact),
  executed_passes:(map(.[$a]|length)|add),emitted_steps:([.[]|.[$a][]|.reply|length]|add),
  first_eos:n(.[$a][0].terminal=="eos"),retained_eos:n(.[$a][-1].terminal=="eos"),
  pairs:(group_by(.pair)|n(length==2 and all(.[];.[$a][-1].exact))),
  regressions:n(.baseline[-1].exact and (.[$a][-1].exact|not)),
  first_wrong:([.[]|.[$a][0].wrong|select(.)]|hist),retained_wrong:([.[]|.[$a][-1].wrong|select(.)]|hist),
  first_events:([.[]|.[$a][0].events[]|[.form,.entry,.action,.resolution]]|hist),
  retained_events:([.[]|.[$a][-1].events[]|[.form,.entry,.action,.resolution]]|hist),
  retained_outstanding_per_row:([.[]|[.[$a][-1].events[]|select(.resolution=="unresolved")]|length]|hist),
  outstanding_per_row:([.[]|[.[$a][0].events[]|select(.resolution=="unresolved")]|length]|hist),
  cleared:([.[]|deltas(.baseline[0];.[$a][0])[]|[.form,.entry,.action]]|hist),
  first_physical_changes:n((.baseline[0]|physical)!=(.[$a][0]|physical)),
  corresponding_retry_changes:n((.[$a]|length)>1 and (.baseline[-1]|physical)!=(.[$a][-1]|physical))};
def arms:[("baseline","form","advance","both") as $a|stats($a)];
{overall:arms,by_ending:(group_by(.ending)|map({ending:.[0].ending,counts:arms})),
 by_intent:(group_by([.ending,.intent])|map({ending:.[0].ending,intent:.[0].intent,counts:arms})),
 by_frame:(group_by([.ending,.intent,.wording])|map({ending:.[0].ending,intent:.[0].intent,wording:.[0].wording,
    policies:[("baseline","form","advance","both") as $a|{arm:$a,rows:length,retry:n((.[$a]|length)>1),
      first_exact:n(.[$a][0].exact),retained_exact:n(.[$a][-1].exact)}]}))}
