def n(test): map(select(test))|length;
def counts: sort_by(tostring)|group_by(.)|map({value:.[0],count:length});
def pairs: map(select(.completion!=null))|group_by(.pair)
  | map(select(length==2 and (map(.completion)|sort)==["continue","stop"]));
def exact_pair($attempt):
  length==2 and (map(.completion)|sort)==["continue","stop"] and
  all(.[]; .grade[$attempt].exact) and (map(.grade[$attempt].ids)|unique|length)==2;
def intent_pair($attempt):
  length==2 and (map(.completion)|sort)==["continue","stop"] and
  all(.[]; .grade[$attempt].decision.followed_intent) and
  (map(.grade[$attempt].decision.actual)|unique|length)==2;
def reports($attempt):
  . as $rows |
  [$rows[].grade[$attempt].intervention_events[]] as $events |
  {exact:n(.grade[$attempt].exact), exact_pairs_distinct:(pairs|n(exact_pair($attempt))),
   exact_pairs_with_all_physical_reads:(pairs|n(exact_pair($attempt) and all(.[];
     .grade[$attempt].units|length>0 and all(.[];.physical_through_period)))),
   correct_opening:n(.grade[$attempt].correct_opening),
   matched_until_decision:n(.grade[$attempt].decision.previous_prefix_exact),
   followed_intent:n(.grade[$attempt].decision.followed_intent),
   opposite_decisions:(pairs|n(intent_pair($attempt))),
   exact_home_stops:n(.grade[$attempt].decision.exact_stop),
   early_eos_before_home_release:n(.grade[$attempt].decision.early_eos),
   opposite_action_with_eos:n(.grade[$attempt].decision.wrong_action_at_eos),
   repeat_opener_from_first_job:n(.grade[$attempt].decision.emitted_repeat_from_first_job),
   equal_id_wrong_repeat_source:n(.grade[$attempt].decision.equal_id_wrong_repeat_source),
   stops:([$rows[].grade[$attempt].stop]|counts),
   steps:([$rows[].grade[$attempt].steps]|counts),
   first_wrong:([$rows[].grade[$attempt].first_wrong|select(.!=null)|
     {offset,expected,actual,expected_piece,actual_piece,reason}]|counts),
   source_by_sentence:[range(0;4) as $j | [$rows[].grade[$attempt].units[$j]|select(.!=null)] |
     {sentence:($j+1), issued:length,
      correct_opener:n(.opener_correct), exact_prefix_through_opener:n(.prefix_exact_through_opener),
      exact_connector:n(.connector.exact),
      named_exact_entry:n(.entry=="exact"), physical_exact_entry:n(.physical_exact_entry),
      physical_equal_id_wrong_source:n(.physical_equal_id_wrong_source),
      physical_equal_id_rival:n(.physical_equal_id_rival),
      named_through_period:n(.through_period), physical_through_period:n(.physical_through_period),
      physical_through_period_with_exact_prefix:n(.physical_through_period and .prefix_exact_through_opener),
      stalled:n(.stalled), reversed:n(.reversed)}],
   cursor:([$rows[].grade[$attempt].cursor_events[].event.transition]|counts),
   home_entry_decisions:([$events[].home_entry | select(.!=null) |
      {decision,reason,action}]|counts),
   opening_decisions:([$events[].retained_opening | select(.!=null) |
      {decision,reason,action}]|counts)};
def summary:
  {issued:length, pairs:(pairs|length), reached:n(.grade.reached),
   earlier_eos:n(.grade.earlier_stop=="eos"), earlier_retry:n(.grade.earlier_retry),
   process_exits:([.[].grade.exit]|counts), retried:n(.grade.retry),
   first:reports("first"), returned:reports("returned"),
   became_exact_on_retry:n(.grade.retry and (.grade.first.exact|not) and .grade.returned.exact),
   lost_exact_on_retry:n(.grade.retry and .grade.first.exact and (.grade.returned.exact|not)),
   first_exact_stops_retried:n(.completion=="stop" and .grade.retry and .grade.first.exact),
   first_exact_stops_kept_on_retry:n(.completion=="stop" and .grade.retry
      and .grade.first.exact and .grade.returned.exact),
   became_exact_stop_on_retry:n(.completion=="stop" and .grade.retry
      and (.grade.first.exact|not) and .grade.returned.exact),
   overwrote_exact_stop_on_retry:n(.completion=="stop" and .grade.retry and
      .grade.first.exact and (.grade.returned.exact|not))};
{overall:summary,
 by_horizon:(map(select(.horizon!=null))|group_by(.horizon)|map({horizon:.[0].horizon}+summary)),
 by_horizon_and_completion:(map(select(.horizon!=null))|group_by([.horizon,.completion])|
   map({horizon:.[0].horizon, completion:.[0].completion}+summary)),
 by_wording:(group_by(.wording)|map({wording:.[0].wording}+summary)),
 by_order:(group_by(.order)|map({order:.[0].order}+summary))}
