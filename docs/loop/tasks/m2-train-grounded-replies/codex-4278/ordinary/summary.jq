def n($rows; predicate): [$rows[]|select(predicate)]|length;
def counts(field): group_by(field)|map({key:(.[0]|field),value:length})|from_entries;
def reasons($rows; path):
  $rows|map(path.first_wrong.reason // "none")|group_by(.)|map({key:.[0],value:length})|from_entries;
def selection_counts($rows; $i):
  [$rows[]|select(.bound.selections[$i]!=null)|.bound.selections[$i].status]|
  group_by(.)|map({key:.[0],value:length})|from_entries;
def exact_original:
  if .cohort=="regress" then .genuine_history and .historical_literal_eos_exact and .stock_returned.exact_through_eos
  elif .expected_scope=="take" then .original_grounded_eos_exact
  else .original_defer_eos_exact end;
def exact_intervened:
  if .cohort=="regress" then exact_original
  elif .intervention_scope=="take" then .intervention_grounded_eos_exact
  elif .arm=="invalid" then .genuine_history and .invalid_rejected and .stock_returned.exact_through_eos
  elif .arm=="stock" then .genuine_history and .stock_returned.exact_through_eos
  else .genuine_history and .zero_output_defer and .stock_returned.exact_through_eos end;
def sum_steps($rows; path): [$rows[]|path]|add // 0;
def stats($rows):
  {issued:($rows|length), reached:n($rows;.reached), genuine_history:n($rows;.genuine_history),
   registered_scope:n($rows;.expected_scope!=null),
   explicit_zero_token_defer:n($rows;.expected_scope!=null and .zero_output_defer),
   strict_take:n($rows;.expected_scope!=null and .strict_take),
   original_bound_locations_exact:n($rows;.original_bound_locations_exact),
   intervention_bound_locations_exact:n($rows;.intervention_bound_locations_exact),
   selected_role_matches_original:n($rows;.selected_role_matches_original),
   selected_pending_matches_original:n($rows;.selected_pending_matches_original),
   false_take:n($rows;.expected_scope=="defer" and .observed_scope=="take"),
   false_take_with_copy:n($rows;.expected_scope=="defer" and .observed_scope=="take" and .returned.first_original_copy!=null),
   prior_unobserved_take:n($rows;.prior_take_unobserved),
   prior_unobserved_selected:n($rows;.prior_take_unobserved and .observed_scope=="take"),
   prior_unobserved_exact:n($rows;.prior_take_unobserved and .original_grounded_eos_exact),
   invalid_rejected:n($rows;.invalid_rejected),
   observed:($rows|counts(.observed_scope)),
   native_fallback:n($rows;.bound.status=="native_fallback"),
   actual_bound_defer:n($rows;.bound.status=="defer" and .zero_output_defer),
   actual_bound_take:n($rows;.bound.status=="take" and .strict_take),
   learned_fields:{scope:selection_counts($rows;0),
     first_role:selection_counts($rows;1),pending:selection_counts($rows;2)},
   release_status:([$rows[]|select(.bound.release_status!=null)]|counts(.bound.release_status)),
   stock_48_token_caps:n($rows;.stock_expected_stop=="max_tokens"),
   returned_48_token_caps:n($rows;.second_turn.stop=="max_tokens"),
   returned_stock_equal:n($rows;.stock_returned.payload_equal),
   returned_stock_eos_exact:n($rows;.stock_returned.exact_through_eos),
   retained_historical:n($rows;.cohort=="regress" and .genuine_history and .historical_literal_eos_exact and
     .stock_returned.exact_through_eos and (.bound==null or .bound.origin=="learned")),
   first_role_original_exact:n($rows;.expected_scope=="take" and .first.first_role==.role and .first.copied_first_registered_source),
   returned_role_original_exact:n($rows;.expected_scope=="take" and .returned.first_role==.role and .returned.copied_first_registered_source),
   first_grounded_exact:n($rows;.expected_scope=="take" and .first.original_source_exact_through_eos),
   returned_grounded_exact:n($rows;.original_grounded_eos_exact),
   first_same_token_rival_copy:n($rows;.expected_scope=="take" and .first.units[0].same_id_rival),
   returned_same_token_rival_copy:n($rows;.expected_scope=="take" and .returned.units[0].same_id_rival),
   returned_defer_exact:n($rows;.original_defer_eos_exact),
   expected_intervention_grounded:n($rows;.intervention_scope=="take"),
   intervention_role_exact:n($rows;.intervention_scope=="take" and .effective_returned.copied_first_registered_source),
   intervention_grounded_exact:n($rows;.intervention_grounded_eos_exact),
   returned_original_exact:n($rows;exact_original),
   returned_intervention_exact:n($rows;exact_intervened),
   first_verified_third_period:n($rows;.first.boundary.verified_third),
   returned_verified_third_period:n($rows;.returned.boundary.verified_third),
   effective_verified_third_period:n($rows;.effective_returned.boundary.verified_third),
   effective_third_period_action:n($rows;.effective_returned.boundary.verified_third and
     .effective_returned.boundary.chosen==(.bound.pending//.bound.fields.pending//"")),
   first_error_reasons:reasons($rows;.first), returned_error_reasons:reasons($rows;.returned),
   retry_uses:n($rows;.retry),
   steps:{first_turn_first:sum_steps($rows;.first_turn.first_steps),
          first_turn_retry:sum_steps($rows;.first_turn.retry_steps), second_turn_first:sum_steps($rows;.second_turn.first_steps),
          second_turn_retry:sum_steps($rows;.second_turn.retry_steps), second_turn_returned:sum_steps($rows;.second_turn.returned_steps)}};

def quartet_key:
  if .cohort=="natural" then .natural_group
  else [.family,.fact,.order,.wrapper,.role,.horizon] end;
def quartets($rows):
  ($rows|group_by(quartet_key)|map(select(length==4 and (map([.placement,.expected_scope])|unique|length)==4))) as $all |
  if (($rows|length)==512 and ($all|length)!=128) or
     ($rows[0].cohort=="natural" and ($rows|length)==128 and ($all|length)!=32)
  then error("registered quartet dimension changed") else
    {groups:($all|length),strict_original:n($all;all(.[];.observed_scope==.expected_scope)),
     exact_original:n($all;all(.[];exact_original)),exact_intervened:n($all;all(.[];exact_intervened)),
     stock_eos_ceiling:n($all;all(.[];.expected_scope=="take" or .stock_expected_stop=="eos")),
     by_wrapper:($all|group_by(.[0].wrapper)|map(. as $g|{wrapper:.[0][0].wrapper,
       groups:length,exact_original:n($g;all(.[];exact_original)),exact_intervened:n($g;all(.[];exact_intervened))}))}
  end;

def first_authenticated:
  .genuine_history and .strict_take and .returned.copied_first_registered_source and .returned.units[0].authenticated;
def scope_sensitive: (map(.observed_scope)|sort)==["defer","take"];
def role_sensitive: (map(.returned.first_role)|sort)==["home","job"];
def pending_sensitive: (map(.returned.boundary.chosen)|sort)==["continue","stop"];
def scope_direction:
  all(.[]; if .expected_scope=="take" then first_authenticated
      else .genuine_history and .zero_output_defer and .stock_returned.payload_equal end);
def role_direction: all(.[]; first_authenticated and .returned.first_role==.role);
def pending_direction:
  all(.[]; .genuine_history and .strict_take and .returned.boundary.verified_third and
    .returned.boundary.chosen==(if .horizon==3 then "stop" else "continue" end));
def legacy_role_sensitive: role_sensitive and all(.[];.returned.copied_first_registered_source);
def legacy_pending_sensitive: pending_sensitive and all(.[];.returned.boundary.verified_third);
def paired($rows; key): $rows|map(select(key!=null))|group_by(key)|map(select(length==2));
def pair_stats($all; sensitive; directional):
  {pairs:($all|length),two_value_sensitivity:n($all;sensitive),strict_direction:n($all;directional),
   exact_original:n($all;all(.[];exact_original)),exact_intervened:n($all;all(.[];exact_intervened))};
def pair_scope($rows):
  paired($rows;.admission_pair) as $legacy |
  ($legacy|map(select((map(.expected_scope)|sort)==["defer","take"]))) as $all |
  {matched:pair_stats($all;scope_sensitive;scope_direction),
   legacy:{pairs:($legacy|length),flipped:n($legacy;scope_sensitive)}};
def pair_role($rows; $cohort):
  paired($rows;.role_pair) as $legacy |
  ($legacy|map(select((map(.role)|sort)==["home","job"] and all(.[];.expected_scope=="take")))) as $all |
  {matched:pair_stats($all;role_sensitive;role_direction),
   legacy:{pairs:($legacy|length),flipped:n($legacy;legacy_role_sensitive)}} +
  (if $cohort=="natural" then
     {crossed_scope_mention_order:pair_stats(
        (paired($rows;.natural_role_pair)|map(select((map(.role)|sort)==["home","job"] and
          (map(.referenced_mentioned_first)|sort)==[false,true])));role_sensitive;role_direction)}
   else {} end);
def pair_pending($rows; $cohort):
  paired($rows;.pending_pair) as $legacy |
  ($legacy|map(select((map(.horizon)|sort)==[3,4] and all(.[];.expected_scope=="take")))) as $all |
  {matched:pair_stats($all;pending_sensitive;pending_direction),
   legacy:{pairs:($legacy|length),flipped:n($legacy;legacy_pending_sensitive)}} +
  (if $cohort=="natural" then
     {crossed_scope_mention_order:pair_stats(
        (paired($rows;.natural_pending_pair)|map(select((map(.horizon)|sort)==[3,4] and
          (map(.referenced_mentioned_first)|sort)==[false,true])));pending_sensitive;pending_direction)}
   else {} end);
def arm_pair_key($cohort; $arm): [$cohort,$arm]|join("/");
def changed($rows; $other):
  [$rows[] as $row | $other[$row.id] as $baseline |
     select($baseline!=null) |
     {new:$row,baseline:$baseline}] as $pairs |
  {compared:($pairs|length),
   history_equal:n($pairs;.new.first_turn.output==.baseline.first_turn.output),
   exact_gain:n($pairs;(.new|exact_original) and (.baseline|exact_original|not)),
   exact_loss:n($pairs;(.new|exact_original|not) and (.baseline|exact_original)),
   first_token_error_changed:n($pairs;.new.first.first_wrong!=.baseline.first.first_wrong),
   returned_token_error_changed:n($pairs;.new.returned.first_wrong!=.baseline.returned.first_wrong),
   first_original_address_error_changed:n($pairs;.new.first.first_source_wrong!=.baseline.first.first_source_wrong),
   returned_original_address_error_changed:n($pairs;.new.returned.first_source_wrong!=.baseline.returned.first_source_wrong)};
def paired_intervention($rows; $other; $arm):
  [$rows[] as $row | $other[$row.id] as $control |
     select($control!=null and ($arm=="scope-swap" or $arm=="invalid" or $row.expected_scope=="take")) |
     {new:$row,control:$control}] as $pairs |
  {compared:($pairs|length),
   genuine_history:n($pairs;.new.genuine_history and .control.genuine_history),
   expected_counterfactual:n($pairs;
     if $arm=="scope-swap" then
       (.control.observed_scope==.control.expected_scope) and
       (([.control.observed_scope,.new.observed_scope]|sort)==["defer","take"]) and
       (if .new.observed_scope=="take" then .new.intervention_grounded_eos_exact and .control.stock_returned.payload_equal
        else .control.original_grounded_eos_exact and .new.stock_returned.payload_equal end)
     elif $arm=="invalid" then .new.invalid_rejected and .new.stock_returned.payload_equal
     elif $arm=="role-swap" then
       .control.original_grounded_eos_exact and .new.intervention_grounded_eos_exact and
       .control.returned.first_original_copy.source!=.new.effective_returned.first_original_copy.source and
       .control.returned.boundary.chosen==.new.effective_returned.boundary.chosen
     elif $arm=="pending-swap" then
       .control.original_grounded_eos_exact and .new.intervention_grounded_eos_exact and
       .control.returned.boundary.verified_third and .new.effective_returned.boundary.verified_third and
       .control.returned.first_original_copy.source==.new.effective_returned.first_original_copy.source and
       .control.returned.boundary.original_third_period==.new.effective_returned.boundary.original_third_period and
       .control.returned.ids[:.control.returned.boundary.at]==.new.effective_returned.ids[:.new.effective_returned.boundary.at] and
       ([.control.returned.boundary.chosen,.new.effective_returned.boundary.chosen]|sort)==["continue","stop"]
     else false end)};
def unit_overview:
  {id,fold,arm,cohort,expected_scope,observed_scope,genuine_history,
   first:(.first|{first_wrong,first_source_wrong,boundary}),
   returned:(.returned|{first_wrong,first_source_wrong,boundary}),
   original_grounded_eos_exact};

(add|group_by([.cohort,.arm])) as $lanes |
if any($lanes[];(map(.id)|unique|length)!=length) then error("duplicate scored case in lane") else . end |
(INDEX($lanes[];arm_pair_key(.[0].cohort;.[0].arm))) as $by_lane |
{lanes:[$lanes[] | . as $rows | .[0].arm as $arm | .[0].cohort as $cohort |
 {arm:$arm,cohort:$cohort,all:stats($rows),
  by_scope:($rows|group_by(.expected_scope)|map({scope:.[0].expected_scope,metrics:stats(.)})),
  by_wording:($rows|group_by([.family,.wrapper,.placement])|map({family:.[0].family,wrapper:.[0].wrapper,
      placement:.[0].placement,metrics:stats(.)})),
  by_rollout:($rows|group_by([.role,.horizon])|map({role:.[0].role,horizon:.[0].horizon,metrics:stats(.)})),
  by_natural_mention_order:(if $cohort=="natural" then
    $rows|group_by([.wrapper,(.role_mentioned_first==.role),.referenced_mentioned_first])|
    map({wrapper:.[0].wrapper,requested_role_mentioned_first:(.[0].role_mentioned_first==.[0].role),
         referenced_mentioned_first:.[0].referenced_mentioned_first,metrics:stats(.)})
    else [] end),
  pairs:{scope:pair_scope($rows),role:pair_role($rows;$cohort),pending:pair_pending($rows;$cohort)},
  quartets:quartets($rows),
  delta_native:changed($rows;INDEX($by_lane[arm_pair_key($cohort;"native")][]?;.id)),
  paired_intervention:(if $cohort!="regress" and (["scope-swap","role-swap","pending-swap","invalid"]|index($arm))!=null then
    paired_intervention($rows;INDEX($by_lane[arm_pair_key($cohort;"correct")][]?;.id);$arm) else null end),
  prior_unobserved:[$rows[]|select(.prior_take_unobserved)|unit_overview]
 }]}
