def n($rows; f): [$rows[]|select(f)]|length;
def by_arm($rows; $arm):
  {enrolled:($rows|length),
   reached:n($rows;.results[$arm].reached),
   take_exact:n($rows;.expected_admission=="take" and .results[$arm].returned.original_source_exact_through_eos),
   defer_stock_eos:n($rows;.expected_admission=="defer" and .results[$arm].signed_stock_payload_equal and
        .results[$arm].returned.exact_through_eos),
   defer_explicit_eos:n($rows;.expected_admission=="defer" and .results[$arm].explicit_stock_defer and
        .results[$arm].returned.exact_through_eos),
   false_take:n($rows;.expected_admission=="defer" and .results[$arm].admission.matched_target==1),
   false_take_with_original:n($rows;.expected_admission=="defer" and .results[$arm].chose_take and
        .results[$arm].returned.copy_reads>0),
   route_abstentions:n($rows;.results[$arm].routing.clause.score!=null and
        .results[$arm].routing.clause.score.selected==null),
   explicit_route_defers:n($rows;.results[$arm].routing.clause.score.selected.target==0),
   absent_relation:n($rows;.results[$arm].routing.clause!=null and .results[$arm].routing.clause.score==null),
   changed_returned_first_error:n($rows;.results[$arm].returned.first_wrong!=.results.joint.returned.first_wrong),
   gained_active_exact:n($rows;.expected_admission=="take" and .results[$arm].returned.original_source_exact_through_eos and
        (.results.joint.returned.original_source_exact_through_eos|not)),
   lost_active_exact:n($rows;.expected_admission=="take" and (.results[$arm].returned.original_source_exact_through_eos|not) and
        .results.joint.returned.original_source_exact_through_eos),
   first_attempt_take_exact:n($rows;.expected_admission=="take" and .results[$arm].first.original_source_exact_through_eos),
   first_attempt_defer_stock_eos:n($rows;.expected_admission=="defer" and .results[$arm].signed_stock_payload_equal and
        .results[$arm].first.exact_through_eos),
   retry_before:n($rows;.placement=="before" and .results[$arm].retry),
   retry_after:n($rows;.placement=="after" and .results[$arm].retry)};
def pairs($pairs; $arm):
  $pairs|group_by([.axis,.subtype,.placement])|map(. as $rows |
    {axis:.[0].axis, subtype:.[0].subtype, placement:.[0].placement,
      pairs:length,strict:n($rows;.results[$arm].strict_flip)});
.rows as $rows | .pairs as $all_pairs |
["joint","matched","displaced","signed"] | map(. as $arm |
    {key:$arm,value:by_arm($rows;$arm)+{pairs:pairs($all_pairs;$arm)}}) | from_entries
