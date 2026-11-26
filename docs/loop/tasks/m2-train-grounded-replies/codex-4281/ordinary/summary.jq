def count(f): map(select(f))|length;
def counts: group_by(.)|map({value:.[0],rows:length});
def exact: .original_grounded_eos_exact or .original_defer_eos_exact;
def addressed_take:
  .genuine_history and .strict_take and .original_bound_locations_exact and
  .returned.units[0].authenticated;
def addressed_defer:
  .genuine_history and .explicit_defer and .original_bound_locations_exact and
  .stock_returned.payload_equal;
def directional:
  if .expected_scope=="take" then addressed_take else addressed_defer end;
def error_census($when):
  {first_wrong_positions:([.[]|.[$when].first_wrong.position]|counts),
   first_wrong_kinds:([.[]|.[$when].first_wrong.reason]|counts),
   caps:count(.[$when].stop=="max_tokens"),
   exhausted_prefix:count(.[$when].stop=="reader_exhausted" and .[$when].first_wrong.reason=="missing"),
   same_token_wrong_original_address:count(.[$when].units[0].same_id_rival)};
def metrics:
  {rows:length, genuine_history:count(.genuine_history), retained:count(.retained),
   gold_scope_addresses:count(.original_bound_locations_exact), statuses:([.[].observed_scope]|counts),
   intervention_scope_addresses:count(.intervention_bound_locations_exact),
   retry:count(.retry), take:(
     map(select(.expected_scope=="take")) |
     {rows:length, admitted:count(.strict_take), addressed:count(addressed_take),
      exact:count(.original_grounded_eos_exact),
      first_attempt:error_census("first"),returned:error_census("returned")}),
   defer:(
     map(select(.expected_scope=="defer")) |
     {rows:length, explicit:count(.explicit_defer),
      false_take:count(.bound.status=="take"), false_take_with_copy:count(.strict_take and .returned.first_original_copy!=null),
      stock_payload:count(.genuine_history and .stock_returned.payload_equal),
      stock_eos:count(.genuine_history and .stock_returned.exact_through_eos),
      explicit_stock_eos:count(.original_defer_eos_exact),
      fallback_stock_eos:count((.explicit_defer|not) and .genuine_history and .stock_returned.exact_through_eos),
      stock_ceiling_caps:count(.stock_expected_stop=="max_tokens"),
      first_attempt:error_census("first"),returned:error_census("returned")}),
   intervention:{take:count(.intervention_scope=="take"),
     grounded_exact:count(.intervention_grounded_eos_exact),
     defer:count(.intervention_scope=="defer"),
     explicit_defer_stock_eos:count(.intervention_scope=="defer" and .explicit_defer and
       .genuine_history and .stock_returned.exact_through_eos)}};
def matched(key; n; eligible):
  map(select(key!=null))|group_by(key)|map(select(length==n and eligible));
def pairs_and_quartets:
  {polarity:(matched(.admission_pair;2;(map(.expected_scope)|sort)==["defer","take"]) |
       {pairs:length, both_flip:count((map(.observed_scope)|sort)==["defer","take"]),
         both_addressed:count(all(.[];directional)),both_exact:count(all(.[];exact))}),
   clause_order:(matched(.clause_pair;2;(map(.gold_clause_order)|sort)==["referenced_first","referenced_second"]) |
       {pairs:length, both_addressed:count(all(.[];directional)),both_exact:count(all(.[];exact))}),
   quartets:(matched(.quartet;4;(map([.expected_scope,.placement])|unique|length)==4) |
       {groups:length, all_addressed:count(all(.[];directional)),all_exact:count(all(.[];exact))})};
add | group_by([.arm,.cohort]) |
map(. as $rows |
  {arm:.[0].arm,cohort:.[0].cohort,overall:metrics, matched:pairs_and_quartets,
   families:(group_by(.family)|map({family:.[0].family,counts:metrics,matched:pairs_and_quartets})),
   historically_unobserved_takes:($rows|map(select(.prior_take_unobserved))|metrics)})
