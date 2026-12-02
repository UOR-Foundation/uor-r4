def count(f): map(select(f))|length;
def counts: group_by(.)|map({value:.[0],rows:length});
def exact: .original_grounded_eos_exact or .original_defer_eos_exact or .retained;
def strict_scope:
  .genuine_history and .original_bound_locations_exact and
  (if .expected_scope=="take" then .strict_take and .returned.units[0].authenticated
   elif .expected_scope=="defer" then .explicit_defer and .stock_returned.payload_equal
   else false end);
def transition(old; new):
  {"unchanged_true":count(old and new),"unchanged_false":count((old|not) and (new|not)),
   "gains":count((old|not) and new),"losses":count(old and (new|not))};
def movement($stage):
  [ .[] | .baseline[$stage].first_wrong.position as $old | .candidate[$stage].first_wrong.position as $new |
    if $old==null and $new==null then "both_no_divergence"
    elif $old==null then "new_error"
    elif $new==null then "removed"
    elif $new<$old then "earlier"
    elif $new>$old then "later"
    else "same_position" end ] | counts;
def stage($name):
  {position_movement:movement($name),
   same_first_wrong_token:count(.baseline[$name].first_wrong==.candidate[$name].first_wrong),
   candidate_caps:count(.candidate[$name].stop=="max_tokens"),
   unchanged_source_error:count(.baseline[$name].first_source_wrong==.candidate[$name].first_source_wrong),
   candidate_first_error_classes:([.[].candidate[$name].first_wrong.reason]|counts),
   frequent_candidate_errors:([.[].candidate[$name].first_wrong|select(.!=null)]|counts|sort_by(-.rows)|.[:8])};
def details:
  {rows:length,genuine_histories:count(.baseline.genuine_history and .candidate.genuine_history),
   same_history:count(.baseline.first_turn.output==.candidate.first_turn.output),
   exact:transition((.baseline|exact);(.candidate|exact)),
   gold_scope_addresses:transition(.baseline.original_bound_locations_exact;.candidate.original_bound_locations_exact),
   strict_scope:transition((.baseline|strict_scope);(.candidate|strict_scope)),
   explicit_defer:transition(.baseline.explicit_defer;.candidate.explicit_defer),
   false_take:transition((.baseline.expected_scope=="defer" and .baseline.bound.status=="take");
     (.candidate.expected_scope=="defer" and .candidate.bound.status=="take")),
   retry:transition(.baseline.retry;.candidate.retry),
   attempted:stage("first"),returned:stage("returned")};
def matched(key; n; eligible):
  map(select(.candidate|key!=null)) | group_by(.candidate|key) | map(select(length==n and eligible));
def paired_stats:
  {polarity:
    (matched(.admission_pair;2;(map(.candidate.expected_scope)|sort)==["defer","take"]) |
      {pairs:length, both_strict:transition(all(.[];.baseline|strict_scope);all(.[];.candidate|strict_scope)),
       both_exact:transition(all(.[];.baseline|exact);all(.[];.candidate|exact))}),
   governing_clause_order:
    (matched(.clause_pair;2;(map(.candidate.gold_clause_order)|sort)==["referenced_first","referenced_second"]) |
      {pairs:length,both_strict:transition(all(.[];.baseline|strict_scope);all(.[];.candidate|strict_scope)),
       both_exact:transition(all(.[];.baseline|exact);all(.[];.candidate|exact))}),
   quartets:
    (matched(.quartet;4;(map([.candidate.expected_scope,.candidate.placement])|unique|length)==4) |
      {groups:length,all_strict:transition(all(.[];.baseline|strict_scope);all(.[];.candidate|strict_scope)),
       all_exact:transition(all(.[];.baseline|exact);all(.[];.candidate|exact))})};

$baseline[0] as $b | $candidate[0] as $c |
if ($b|map(.id))!=($c|map(.id)) or ($c|length)!=$expected or ($c|map(.id)|unique|length)!=$expected or
   (($b+$c)|any(.cohort!=$cohort)) then
  error("unequal or incomplete baseline and candidate cases")
else
  [range($expected) as $i | {baseline:$b[$i],candidate:$c[$i]}] as $pairs |
  {cohort:$cohort,overall:($pairs|details),matched:($pairs|paired_stats),
   by_scope:($pairs|group_by(.candidate.expected_scope)|map({scope:.[0].candidate.expected_scope,metrics:details})),
   by_family:($pairs|group_by(.candidate.family)|map({family:.[0].candidate.family,metrics:details,matched:paired_stats})),
   previously_unobserved_take:($pairs|map(select(.candidate.prior_take_unobserved))|details),
   first_error_changes:[$pairs[] | select(.baseline.first.first_wrong!=.candidate.first.first_wrong or
     .baseline.returned.first_wrong!=.candidate.returned.first_wrong) |
     {id:.candidate.id,family:.candidate.family,scope:.candidate.expected_scope,
      baseline:{attempted:.baseline.first.first_wrong,returned:.baseline.returned.first_wrong},
      candidate:{attempted:.candidate.first.first_wrong,returned:.candidate.returned.first_wrong}}]}
end
