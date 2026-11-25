# Combine two independently graded ordinary captures on the literal prompt ID.
# The first input is the relation readback, with the fixed-window records in $fixed.
def compare_controls($fixed; $relation):
  all(["signed","joint"][]; . as $arm |
    $fixed.results[$arm].first == $relation.results[$arm].first and
    $fixed.results[$arm].returned == $relation.results[$arm].returned);

INDEX($fixed[]; .id) as $by_id |
if (.rows | length) != 512 or ($by_id|length) != 512 or
   ([.rows[].id]|unique|length) != 512 then error("incomplete ordinary panel") else . end |
(["prompt_id","family","neutral_clause","wrapper","request","reader","retry",
  "first_attempt_error","first_attempt_expected_id","first_attempt_returned_id",
  "returned_error","expected_id","returned_id","returned_error_reason",
  "source_error","expected_source","read_source","same_token_at_wrong_source",
  "first_attempt_eos_exact","returned_eos_exact","first_attempt_source_eos_exact",
  "returned_source_eos_exact"] | @tsv),
(.rows[] as $row | $by_id[$row.id] as $other |
 if $other == null or
    ([$row.family,$row.placement,$row.wrapper,$row.expected_admission] !=
     [$other.family,$other.placement,$other.wrapper,$other.expected_admission]) or
    (compare_controls($other; $row) | not) then error("inconsistent controls for " + $row.id) else . end |
 ($other.results + $row.results) as $results |
 ["signed","joint","capped","uncapped","matched","displaced"][] as $arm |
 $results[$arm] as $read | $read.first as $first | $read.returned as $final |
 [$row.id,$row.family,$row.placement,$row.wrapper,$row.expected_admission,$arm,$read.retry,
  $first.first_wrong.index,$first.first_wrong.expected_id,$first.first_wrong.actual_id,
  $final.first_wrong.index,$final.first_wrong.expected_id,$final.first_wrong.actual_id,$final.first_wrong.reason,
  $final.first_wrong_origin.index,$final.first_wrong_origin.expected_source,$final.first_wrong_origin.actual_source,
  $final.first_wrong_origin.same_id_wrong_source,$first.exact_through_eos,$final.exact_through_eos,
  $first.original_source_exact_through_eos,$final.original_source_exact_through_eos] | @tsv)
