def n(f): map(select(f))|length;
def counts: group_by(.)|map({value:.[0],count:length});
def grouped:
   {rows:length, first_exact:n(.passes[0].exact), retained_exact:n(.passes[-1].exact),
    first_eos:n(.passes[0].terminal=="eos"), retained_eos:n(.passes[-1].terminal=="eos"),
    retries:n((.passes|length)==2),
    retries_without_control:n((.passes|length)==2 and (.passes[-1].has_same_phase_control|not)),
    pairs_exact:(group_by(.pair)|n(length==2 and all(.[];.passes[-1].exact))),
    first_branch_exact:n(.passes[0].branch_exact),
    retained_branch_exact:n(.passes[-1].branch_exact),
    correct_branch_wrong_retained:n(.passes[-1].branch_exact and (.passes[-1].exact|not)),
    correct_branch_gate:([.[]|.passes[-1]|select(.branch_exact)|.fourth_home_gate.status]|counts),
    first_branch:([.[].passes[0].target_step.emitted]|counts),
    retained_branch:([.[].passes[-1].target_step.emitted]|counts),
    first_lookup_outcomes:([.[].passes[0].third_period.original_lookup.outcome]|counts),
    first_wrong:([.[].passes[0].wrong|select(.!=null)]|counts),
    retained_wrong:([.[].passes[-1].wrong|select(.!=null)]|counts),
    first_unresolved:([.[].passes[0].unresolved[]|[.index,.form,.entry,.dependency.failure]]|counts),
    retained_unresolved:([.[].passes[-1].unresolved[]|[.index,.form,.entry,.dependency.failure]]|counts)};
def by_arm:
  group_by(.arm)|map({arm:.[0].arm,counts:grouped,
    by_intent:(group_by(.intent)|map({intent:.[0].intent,counts:grouped})),
    by_ending_intent:(group_by([.ending,.intent])|map({ending:.[0].ending,intent:.[0].intent,counts:grouped})),
    by_wording:(group_by([.ending,.intent,.wording])|map({ending:.[0].ending,intent:.[0].intent,wording:.[0].wording,counts:grouped}))});
($nothing[0]|INDEX(.id)) as $n |
($home[0]|INDEX(.id)) as $h |
($ordinary[0]|INDEX(.id)) as $o |
map(. as $native | $o[.id] as $ord |
  (if .intent=="stop" then $n[.id] else $h[.id] end) as $matched |
  (if .intent=="stop" then $h[.id] else $n[.id] end) as $crossed |
  if $ord.id==null or $matched.id==null or $crossed.id==null then error("missing arm " + .id) else . end |
  {native:$native,ordinary:$ord,matched:($matched + {arm:"matched"}),crossed:($crossed + {arm:"crossed"}),
   nothing:$n[.id],home:$h[.id],
   native_ordinary_forms_equal:($native.passes[0].third_period.native_read.effective_forms==$ord.passes[0].third_period.native_read.effective_forms),
   native_ordinary_key_equal:($native.passes[0].third_period.original_lookup.history==$ord.passes[0].third_period.original_lookup.history),
   native_ordinary_same_branch:($native.passes[0].target_step.emitted==$ord.passes[0].target_step.emitted)}
) as $rows |
{arms:([$rows[]|.native,.ordinary,.matched,.crossed,.nothing,.home]|by_arm),
  fixed_controls:{
    same_target_token:($rows|n(.nothing.passes[0].target_step.emitted==.home.passes[0].target_step.emitted)),
    home_eos_at_branch:($rows|n(.home.passes[0].target_step.emitted==1)),
    nothing_eos_at_branch:($rows|n(.nothing.passes[0].target_step.emitted==1)),
    crossed_first_wrong_at_branch:($rows|n(.crossed.passes[0].wrong.relative==0))
  },
  native_vs_ordinary:{
    same_forms:($rows|n(.native_ordinary_forms_equal)),
    same_key:($rows|n(.native_ordinary_key_equal)),
    same_first_branch:($rows|n(.native_ordinary_same_branch)),
    recovered:($rows|n((.native.passes[-1].exact|not) and .ordinary.passes[-1].exact)),
    regressed:($rows|n(.native.passes[-1].exact and (.ordinary.passes[-1].exact|not)))
  },
  transitions:($rows|map({id:.native.id,pair:.native.pair,intent:.native.intent,ending:.native.ending,
      first_tokens:[.native,.ordinary,.matched,.crossed]|map(.passes[0].target_step.emitted),
      retained_exact:[.native,.ordinary,.matched,.crossed]|map(.passes[-1].exact),
      retry:[.native,.ordinary,.matched,.crossed]|map((.passes|length)==2),
      wrong:[.native,.ordinary,.matched,.crossed]|map(.passes[-1].wrong)}))}
