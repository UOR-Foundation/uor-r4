def counts: group_by(.) | map({value:.[0],n:length});
def summary:
  {replies:length, exact:map(select(.result.exact))|length,
   exact_stop:map(select(.intent=="stop" and .result.exact))|length,
   exact_continue:map(select(.intent=="continue" and .result.exact))|length,
   exact_pairs:(group_by(.pair)|map(select(length==2 and all(.[];.result.exact)))|length),
   terminals:map(.result.terminal)|counts,
   first_wrong:map([.result.first_wrong.offset,.result.first_wrong.gold,.result.first_wrong.step.emitted])|counts,
   first_after_boundary:map([.result.downstream.offset,.result.downstream.gold,.result.downstream.step.emitted,
     .result.downstream.step.form,.result.downstream.step.action,.result.downstream.step.kind])|counts,
   normal_next:map([.result.next.gold,.result.next.decision.step.emitted,
     .result.next.decision.step.entry,.result.next.decision.source_role,
     .result.next.decision.lookup.outcome])|counts,
   target_winner:map([.result.boundary.winner.original_slot,.result.boundary.token])|counts};
def tabulate:
  . as $rows |
  reduce ["native","block","assistant"][] as $arm ({};
    .[$arm] = (reduce ["first","retained"][] as $pass ({};
      .[$pass] = ([$rows[] | .result = .[$arm][if $pass=="first" then 0 else -1 end] |
          {ending,pair,intent,wording,result}] |
        {total:summary,by_ending:group_by(.ending)|map({ending:.[0].ending}+summary),
          by_frame:(group_by([.ending,.wording])|map({ending:.[0].ending,wording:.[0].wording,
            replies:length,exact:(map(select(.result.exact))|length)}) )}))));
{fixed_states:[
   {state:"nothing",all:(.[0]|tabulate)}, {state:"home",all:(.[1]|tabulate)}],
 matched_intents:([.[0][]|select(.intent=="stop")]+[.[1][]|select(.intent=="continue")]|tabulate)}
