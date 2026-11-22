def hist: group_by(.) | map({value:.[0],count:length});
def group_result:
  . as $r | {wording:.[0].wording, rows:length,exact_stop:([.[]|select(.intent=="stop" and .passes[-1].exact)]|length),
    exact_continue:([.[]|select(.intent=="continue" and .passes[-1].exact)]|length),
    exact_pairs:(group_by(.pair)|map(select(length==2 and all(.[];.passes[-1].exact)))|length),
    first_exact:([.[]|select(.passes[0].exact)]|length),retried:(map(select(.retry))|length),
    returned_wrong:([.[].passes[-1].wrong|select(.!=null)]|hist),
    first_wrong:([.[].passes[0].wrong|select(.!=null)]|hist),
    first_keys:(map(.passes[0].boundary|{symbols,history,forms,tail})|hist),
    retained_rows:(map(.passes[-1].boundary|{rows,occupied,qualified_you,outcome,actual})|hist),
    offset1_sources:(map(.passes[0].job_open[1].source!=null)|hist),
    unresolved:(map(.passes[0].first_unresolved)|hist)};
{rows:length,matched_pairs:(group_by(.pair)|length),by_wording:(group_by(.wording)|map(group_result)),
 first_exact:(map(select(.passes[0].exact))|length),retained_exact:(map(select(.passes[-1].exact))|length),
 fully_exact_pairs:(group_by(.pair)|map(select(length==2 and all(.[];.passes[-1].exact)))|length),
 changed_first_error_on_retry:([.[]|select(.retry and .passes[0].wrong!=.passes[-1].wrong)]|length),
 changed_tokens_on_retry:([.[]|select(.retry and .passes[0].reply!=.passes[-1].reply)]|length)}
