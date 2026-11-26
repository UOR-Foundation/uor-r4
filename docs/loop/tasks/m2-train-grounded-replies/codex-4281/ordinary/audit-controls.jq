def count(f): map(select(f))|length;
def valid:
  .genuine_history and .intervention_bound_locations_exact and
  .observed_scope==.intervention_scope and
  (if .intervention_scope=="take" then
    .strict_take and .intervention_grounded_eos_exact and
    .effective_first.original_source_exact_through_eos
  else .explicit_defer and .stock_returned.payload_equal end);
def failure:
  {id,family,gold:.intervention_scope,observed:.observed_scope,genuine_history,
   addressed:.intervention_bound_locations_exact,first:.effective_first.first_wrong,
   returned:.effective_returned.first_wrong,source:.effective_returned.first_source_wrong,
   stock_match:.stock_returned.payload_equal,stock_stop:.stock_expected_stop};
def stats:
  {rows:length,genuine_history:count(.genuine_history),
   exact_intervention_addresses:count(.intervention_bound_locations_exact),
   supplied_grounded_expected:count(.intervention_scope=="take"),
   supplied_grounded_exact:count(.intervention_grounded_eos_exact),
   supplied_grounded_first_exact:count(.intervention_scope=="take" and .effective_first.original_source_exact_through_eos),
   supplied_defer_expected:count(.intervention_scope=="defer"),
   supplied_defer_stock_payload:count(.intervention_scope=="defer" and .explicit_defer and .stock_returned.payload_equal),
   supplied_defer_stock_eos:count(.intervention_scope=="defer" and .explicit_defer and .stock_returned.exact_through_eos),
   supplied_defer_stock_caps:count(.intervention_scope=="defer" and .stock_expected_stop=="max_tokens"),
   supplied_defer_stock_exhausted:count(.intervention_scope=="defer" and .stock_expected_stop=="reader_exhausted"),
   direction_failures:(map(select(valid|not)|failure))};

$correct[0] as $c | $swapped[0] as $s |
if ($c|length)!=256 or ($s|map(.id))!=($c|map(.id)) or ($c|map(.id)|unique|length)!=256 then
  error("supplied audit requires matched complete 256-row capture pairs")
else
  [range(256) as $i |
   {correct:$c[$i],swap:$s[$i]}] as $pairs |
  {correct:($c|stats),swap:($s|stats),
   by_family:([$c[],$s[]]|group_by([.arm,.family])|map({arm:.[0].arm,family:.[0].family,metrics:stats})),
   pairs:{rows:($pairs|length), both_act:($pairs|count((.correct|valid) and (.swap|valid))),
     flipped:($pairs|count(([.correct.observed_scope,.swap.observed_scope]|sort)==["defer","take"])),
     held_action_fields:($pairs|count(
       .correct.bound.first_role==.swap.bound.first_role and .correct.bound.pending==.swap.bound.pending and
       .correct.bound.fields.first_role==.swap.bound.fields.first_role and
       .correct.bound.fields.pending==.swap.bound.fields.pending)),
     history_equal:($pairs|count(.correct.first_turn.output==.swap.first_turn.output))}}
end
