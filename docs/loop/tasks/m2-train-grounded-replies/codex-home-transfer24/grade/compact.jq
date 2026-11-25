. as $summary |
{
  issued,matched_pairs,unchanged_prefixes,unchanged_stops,
  stock:[.stock[]|{action,issued:.score.issued,exact:.score.literal_exact,
    terminals:.score.terminals,first_errors:.score.first_wrong_tokens}],
  arms:[.arms[]| .arm as $arm |
    {arm,paired_literal_exact,paired_original_address_exact,
      directions:[.directions[]|
        {action,issued:.returned.issued,returns_literal_exact:.returned.literal_exact,
         returns_address_exact:.returned.original_address_exact,
         first_literal_exact:.first.literal_exact,first_address_exact:.first.original_address_exact,
         third_release:.returned.third_release,fourth_opening:.returned.fourth_opening,
         literal_home_periods:.returned.fourth_literal_period,
         physical_home_periods:.returned.fourth_physical_period,
         contradictory_home_sources:.returned.contradictory_fourth_source,
         gate_eos:.returned.verified_diagnostic_eos,
         native_or_gate_terminals:.returned.terminals,
         early_eos:.returned.early_eos,late_eos:.returned.late_eos,missing_eos:.returned.missing_eos,
         extra_token:.returned.extra_token,retried,all_pass_steps,
         first_errors:.returned.first_wrong_tokens}]}],
  home_failure_by_value:[
    ($summary.arms[]|.arm) as $arm |
    {arm:$arm,values:([$by_row[0][]|select(.release_action=="home" and
      (.arms[$arm].returned.literal_exact|not)) |
      {home:.original_sources.home.value, error:.arms[$arm].returned.first_wrong_token,
       status:.arms[$arm].returned.fourth_release.receipt.status} |
      {home,status,offset:.error.offset,expected:.error.expected,observed:.error.observed}] |
      group_by([.home,.status,.offset,.expected.id,.observed.id]) |
      map(.[0]+{count:length}))}]
}
