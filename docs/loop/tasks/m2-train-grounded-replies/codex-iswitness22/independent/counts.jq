def count(stream): [stream]|length;
def freq: sort | group_by(.)|map({value:.[0],n:length});
def counts:
  . as $rows | {
    rows:length,
    retry:count(.[]|select(.retry)),
    first_eos:count(.[]|select(.passes[0].eosed)),
    returned_eos:count(.[]|select(.passes[-1].eosed)),
    first_exact:count(.[]|select(.passes[0].exact)),
    returned_exact:count(.[]|select(.passes[-1].exact)),
    first_address_proofs:count(.[]|select(.passes[0].target.proof!=null)),
    returned_address_proofs:count(.[]|select(.passes[-1].target.proof!=null)),
    first_wrong_presentations:count(.[]|select(.passes[0].presentation.presented_source!=null and
      .passes[0].presentation.presented_source!=.passes[0].target.proof.assistant_is)),
    first_target_only:count(.[]|select(.passes[0].target.proof!=null and
      ([.passes[0].misses[]|select(.old=="unresolved")|.ordinal])==[.passes[0].target.ordinal])),
    first_target_plus_other:count(.[]|select(.passes[0].target.proof!=null and
      ([.passes[0].misses[]|select(.old=="unresolved")]|length)>1)),
    first_candidate_outcomes:([.[]|.passes[0].candidate_outcome]|freq),
    returned_candidate_outcomes:([.[]|.passes[-1].candidate_outcome]|freq),
    first_retry_event_reasons:([.[]|.passes[0].retry_reasons[] |
      {index,form,tier,entry,kind:.dependency.kind,failure:.dependency.failure}]|freq),
    first_wrong:([.[]|.passes[0].first_wrong |
      if .==null then null else {index,expected,actual,action:.step.action,step_kind:.step.kind} end]|freq),
    returned_first_wrong:([.[]|.passes[-1].first_wrong |
      if .==null then null else {index,expected,actual,action:.step.action,step_kind:.step.kind} end]|freq),
    exact_pairs:(group_by(.pair)|map(select(length==2 and (map(.intent)|unique|length)==2)) as $pairs |
      {pairs:($pairs|length),
       first_exact_both:count($pairs[]|select(all(.[];.passes[0].exact))),
       returned_exact_both:count($pairs[]|select(all(.[];.passes[-1].exact)))}),
    concrete_proof:(first($rows[]|select(.passes[0].target.proof!=null)|
      {id,proof:.passes[0].target.proof,presentation:.passes[0].presentation}) // null)
  };
. as $rows |
{fixed:($rows|group_by(.state)|map({state:.[0].state,counts:counts})),
 matched:($rows|map(select(.matched))|counts),
 crossed:($rows|map(select(.matched|not))|counts),
 by_scenario:($rows|group_by([.matched,.intent,.ending])|
   map({matched:.[0].matched,intent:.[0].intent,ending:.[0].ending,counts:counts}))}
