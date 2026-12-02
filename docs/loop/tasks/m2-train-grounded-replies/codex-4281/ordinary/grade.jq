include "score";

INDEX($codec[0].model.vocab|to_entries[]; .value|tostring)|map_values(.key) as $pieces |
INDEX($reference[0][];.id) as $ref |
(if $arm=="baseline" or $arm=="candidate" then "learned-scope" else $arm end) as $instrument |
grade($raw; $reference[0]; $instrument; $cohort; $pieces) |
map(.arm=$arm | . as $row | $ref[.id] as $oracle |
  .clause_pair = $oracle.clause_pair |
  .gold_clause_order = $oracle.gold_clause_order |
  .quartet = ($oracle.natural_group // [
    $oracle.family,$oracle.fact,$oracle.order,$oracle.wrapper,$oracle.requested_role,$oracle.requested_horizon]) |
  .explicit_defer = (.bound.status=="defer" and .zero_output_defer) |
  .original_defer_eos_exact = (.explicit_defer and .genuine_history and
    .expected_scope=="defer" and .stock_returned.exact_through_eos) |
  .retained = ($cohort=="regress" and .genuine_history and .historical_literal_eos_exact and
    .stock_returned.exact_through_eos and (.bound==null or .bound.origin=="learned")) |
  .first |= (if .first_wrong==null then . else .first_wrong |=
    (.position=.index+1 | .expected_piece=$pieces[.expected_id|tostring] |
      .actual_piece=$pieces[.actual_id|tostring]) end) |
  .returned |= (if .first_wrong==null then . else .first_wrong |=
    (.position=.index+1 | .expected_piece=$pieces[.expected_id|tostring] |
      .actual_piece=$pieces[.actual_id|tostring]) end))
