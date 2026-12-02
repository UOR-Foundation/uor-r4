def n(test): map(select(test)) | length;
def counts: sort_by(tostring) | group_by(.) | map({value:.[0], count:length});
def pairs:
  map(select(.horizon == 3 or .horizon == 4)) | group_by(.pair) |
  if all(.[]; length == 2 and (map(.completion)|sort) == ["home","stop"]) then .
  else error("invalid paired input inventory") end;

def attempt($side; $refs):
  . as $rows |
  {exact:n(.grade[$side].exact),
   exact_pairs:(pairs | n(all(.[]; .grade[$side].exact)
     and (map(.grade[$side].ids)|unique|length) == 2)),
   exact_pairs_with_all_physical_reads:(pairs | n(all(.[];
     .grade[$side].exact and (.grade[$side].units | all(.[];.physical_through_period))))),
   termination:([$rows[].grade[$side].stop] | counts),
   steps:([$rows[].grade[$side].steps] | counts),
   first_errors:([$rows[].grade[$side].first_wrong | select(. != null) |
     {offset, expected, actual, reason}] | counts),
   matched_through_second:n($refs[.id].home_decision_offset as $i |
     $i != null and .grade[$side].ids[:$i] == .expected[:$i]),
   matched_through_decision:n(.grade[$side].decision.previous_prefix_exact),
   accepted_gold_decision:n(.grade[$side].decision.followed_intent),
   exact_stop_at_decision:n(.grade[$side].decision.exact_stop),
   before_gold_decision_eos:n(.grade[$side].decision.early_eos),
   fourth_home_named_at_anchor:n(
     select(.completion == "home") |
     .grade[$side].decision as $d |
     ($d.first_generated_job_address + $refs[.id].units[1].output_start) as $first_home |
     $d.followed_intent and $d.read.address == $first_home and $d.read.token_at_address == 617),
   fourth_home_at_physical_anchor:n(
     select(.completion == "home") |
     .grade[$side].decision as $d |
     ($d.first_generated_job_address + $refs[.id].units[1].output_start) as $first_home |
     $d.followed_intent and $d.read.physical_address == $first_home and $d.read.physical_token == 617),
   source_by_sentence:[range(0;4) as $i |
     [$rows[].grade[$side].units[$i] | select(. != null)] |
     {sentence:($i+1), issued:length,
      opener_exact:n(.opener_correct), prefix_exact_through_opener:n(.prefix_exact_through_opener),
      named_entry_exact:n(.entry=="exact"), physical_entry_exact:n(.physical_exact_entry),
      physical_entry_rival:n(.physical_equal_id_rival),
      physical_entry_other_equal_id:n(.physical_equal_id_wrong_source and (.physical_equal_id_rival|not)),
      named_through_period:n(.through_period), physical_through_period:n(.physical_through_period),
      physical_through_period_on_gold:n(.physical_through_period and .prefix_exact_through_opener)}]};

def report($refs):
  {issued:length, reached:n(.grade.reached),
   process_errors:n(.grade.exit != 0), pairs:(pairs|length), retries:n(.grade.retry),
   first_exact_stops_retried:n(.completion=="stop" and .grade.retry and .grade.first.exact),
   first_exact_stops_kept:n(.completion=="stop" and .grade.retry and .grade.first.exact and .grade.returned.exact),
   first_exact_stops_lost:n(.completion=="stop" and .grade.retry and .grade.first.exact and (.grade.returned.exact|not)),
   first:attempt("first";$refs), returned:attempt("returned";$refs)};

($reference[0] | INDEX(.id)) as $refs |
{overall:report($refs),
 by_order:(group_by(.order) | map({order:.[0].order} + report($refs))),
 by_wording:(group_by(.wording) | map({wording:.[0].wording} + report($refs))),
 by_action:(group_by(.completion) | map({completion:.[0].completion} +
   (map(.horizon = null) | report($refs))))}
