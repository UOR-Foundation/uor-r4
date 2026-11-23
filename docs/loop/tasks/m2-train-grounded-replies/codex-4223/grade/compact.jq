def hist(f): group_by(f)|map({value:(.[0]|f),rows:length});
def attempt_counts: {generated,eos,literal_exact,physical_exact};
def the_arms:
  map_values({
    rows,admitted,abstained,original_span_exact,exact_asserted_address,attempts,retries,
    matched_complete_trace,divergent_complete_trace,
    first:(.first|attempt_counts),returned:(.returned|attempt_counts)});
def case:
  .scores.relation.returned as $a |
  {id,assertion,competitor,mention_order,terminal,home,foil,
   physical:$a.physical_first_wrong,literal:$a.literal_first_wrong};
def classify:
  .scores.relation.returned.physical_first_wrong |
  if .actual_source!=null then "wrong_address"
  elif .actual_token==.expected_token then "same_id_no_source"
  else "different_id_no_source" end;
def failure_examples:
  group_by([.assertion,.mention_order,classify])|map(.[0]|case);
($summary[0] | {positive_rows,negative_rows,positives:(.positives|the_arms),
  by_assertion:(.by_assertion|map({assertion,old_downstream_gate_eligible,arms:(.arms|the_arms)})),
  by_mention:(.by_mention|map({competitor,mention_order,arms:(.arms|the_arms)})),
  paired_terminal,negatives}) +
{relation_generated_mismatches:(
  [ .[] | select(.scores.relation.positive_outcome=="generated_mismatch") ] |
  {cases:length,first_physical:hist([.assertion,.mention_order,classify]),
   writer_gate:hist(.scores.relation.returned.home_gate.status),
   home_value_status:hist(.scores.relation.returned.home_value.status),
   examples:failure_examples})}
