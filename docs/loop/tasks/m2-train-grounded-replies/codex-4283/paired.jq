# Join the two opposed prompts before crediting any successful flip.
def count(f): map(select(f))|length;
def addressed: .original_bound_locations_exact==true;
def policy: .observed_scope==.expected_scope and
  (if .expected_scope=="defer" then .explicit_defer else .bound.status=="take" end);
def visible: .genuine_history and
  (if .expected_scope=="take" then .original_grounded_eos_exact else .stock_returned.exact_through_eos end);
def strict: .original_grounded_eos_exact or .original_defer_eos_exact;
def measures:
  . as $rows | group_by(.admission_pair) as $groups |
  if any($groups[];length!=2 or .[0].admission_pair==null or (map(.expected_scope)|sort)!=["defer","take"])
  then error("invalid opposed enrollment") else
    {rows:length,pairs:($groups|length),correct_original_address_rows:count(addressed),
     correct_explicit_action_rows:count(policy),false_take:count(.expected_scope=="defer" and .bound.status=="take"),
     true_explicit_defer:count(.expected_scope=="defer" and .explicit_defer),
     abstention:count(.bound.status!="take" and .bound.status!="defer"),retries:count(.retry),
     grounded_eos:count(.expected_scope=="take" and .original_grounded_eos_exact),
     excluded_stock_eos:count(.expected_scope=="defer" and .stock_returned.exact_through_eos),
     explicit_excluded_stock_eos:count(.original_defer_eos_exact),
     visible_eos:count(visible),both_original_addresses:($groups|count(all(.[];addressed))),
     both_correct_explicit_actions:($groups|count(all(.[];policy))),
     both_visible_eos:($groups|count(all(.[];visible))),both_strict_eos:($groups|count(all(.[];strict))),
     first_wrong:($rows|group_by(.expected_scope)|map({direction:.[0].expected_scope,
       attempted:[.[].first.first_wrong|select(.!=null)]|group_by([.position,.expected_id,.actual_id,.reason])|map({token:.[0],rows:length}),
       returned:[.[].returned.first_wrong|select(.!=null)]|group_by([.position,.expected_id,.actual_id,.reason])|map({token:.[0],rows:length})}))}
  end;
if length!=256 or (map(.id)|unique|length)!=256 or (map(.admission_pair)|unique|length)!=128 or
  any(.[]; .genuine_history!=true) then error("incomplete or unauthenticated held panel") else
  {overall:measures,by_family:group_by(.family)|map({family:.[0].family,metrics:measures})}
end
