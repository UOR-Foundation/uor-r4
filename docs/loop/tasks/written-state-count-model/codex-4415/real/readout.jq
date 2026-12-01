map(select(.arm == "frequency-additive" or .arm == "frequency-count-first")) |
if length != 24 then error("expected 24 physical rows") else . end |
group_by(.arm) | map(. as $rows | [$rows[].steps[]] as $steps | [$rows[].steps[0]] as $first |
  if ($rows|length)!=12 or any($steps[];.prior_winner!=.prior_trace.token or
    .frequency.prior_q48!=.prior_q48 or (.frequency.frequencies|add)!=.frequency.count_sum or
    .frequency.additive_q48!=(.prior_q48+.frequency.count_sum*4294967296)) then error("invalid winner or arithmetic") else . end |
  {arm:$rows[0].arm,replies:($rows|length),steps:($steps|length),
   steps_overriding_prior:([$steps[]|select(.id!=.prior_winner)]|length),
   openings_overriding_prior:([$first[]|select(.id!=.prior_winner)]|length),
   distinct_openings:([$first[].id]|unique|length),
   openings_matching_reference_space:([$first[]|select(.id==223)]|length),
   openings_with_positive_count:([$first[]|select(.frequency.count_sum>0)]|length),
   opening_count_range:[([$first[].frequency.count_sum]|min),([$first[].frequency.count_sum]|max)],
   max_opening_prior_deficit_q48:([$first[]|.prior_trace.mass_q48-.prior_q48]|max),
   natural_eos:([$rows[]|select(.stop=="eos")]|length)})
