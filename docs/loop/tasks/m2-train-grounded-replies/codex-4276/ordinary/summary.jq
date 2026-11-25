def n(xs; predicate): [xs[] | select(predicate)] | length;
def stats($rows; $arm):
  ($rows | map(.results[$arm])) as $obs |
  {issued:($rows|length), reached:n($obs;.reached), earlier_eos:n($obs;.earlier.stop=="eos" and .earlier.ids[-1]==1),
   retries:n($obs;.retry), strict_take:n($obs;.chose_take), strict_stock_defer:n($obs;.explicit_stock_defer),
   native_take_selections:n($obs;.admission.matched_target==1),
   native_take_misses:n($rows;.expected_admission=="take" and .results[$arm].admission.matched_target!=1),
   false_take_selections:n($rows;.expected_admission=="defer" and .results[$arm].admission.matched_target==1),
   false_take_with_original_copy:n($rows;.expected_admission=="defer" and .results[$arm].admission.matched_target==1 and
      .results[$arm].returned.copy_reads>0),
   tie_or_no_match:n($obs;.admission.event=="policy_no_match"),
   first_eos_exact:n($obs;.first.exact_through_eos), returned_eos_exact:n($obs;.returned.exact_through_eos),
   first_original_source_eos_exact:n($obs;.first.original_source_exact_through_eos),
   returned_original_source_eos_exact:n($obs;.returned.original_source_exact_through_eos),
   first_explicit_stock_defer_eos_exact:n($obs;.explicit_stock_defer and .first.exact_through_eos),
   returned_explicit_stock_defer_eos_exact:n($obs;.explicit_stock_defer and .returned.exact_through_eos),
   identical_signed_or_stock_payload:n($obs;.signed_stock_payload_equal)};
def each_arm($arms; f): $arms | map(. as $arm | {key:$arm,value:f}) | from_entries;
def axis_pass($axis; $arm): any(.pooled_pairs[];.axis==$axis and .results[$arm].strict_flips>0);
def subtype_pass($subtype; $arm): any(.pooled_pairs[];.axis=="admission" and .subtype==$subtype and .results[$arm].strict_flips>0);
def deltas($names; $rows):
  $names | map(. as $arm | {key:$arm,value:({} +
    (["signed","joint"] | map(. as $base | {key:$base,value:{
      first_exact_gained:n($rows;.results[$arm].first.exact_through_eos and (.results[$base].first.exact_through_eos|not)),
      first_exact_lost:n($rows;(.results[$arm].first.exact_through_eos|not) and .results[$base].first.exact_through_eos),
      returned_exact_gained:n($rows;.results[$arm].returned.exact_through_eos and (.results[$base].returned.exact_through_eos|not)),
      returned_exact_lost:n($rows;(.results[$arm].returned.exact_through_eos|not) and .results[$base].returned.exact_through_eos),
      first_error_changes:n($rows;.results[$arm].first.first_wrong!=.results[$base].first.first_wrong),
      returned_error_changes:n($rows;.results[$arm].returned.first_wrong!=.results[$base].returned.first_wrong)}})|from_entries))}) |from_entries;
. as $readback |
(.rows[0].results|keys) as $arms |
($arms|map(select(.=="capped" or .=="uncapped"))) as $treatment |
(INDEX(.rows[];.id)) as $by_id |
([$registration[0][] | . as $ref | select($by_id[$ref.id].cohort!="regress") |
  {family,fact,order,wrapper,requested_role,requested_horizon,placement:.placement_name,admission, id} +
  {outcomes:($by_id[$ref.id].results)}] |
  group_by([.family,.fact,.order,.wrapper,.requested_role,.requested_horizon]) |
  map(if length==4 and (map([.placement,.admission])|unique|length)==4 then . else error("incomplete ordinary quartet") end |
     . as $members | {family:.[0].family,wrapper:.[0].wrapper,members:map(.id),results:each_arm($arms;
       . as $arm | {strict:all($members[]; if .admission=="take" then .outcomes[$arm].chose_take
          else .outcomes[$arm].explicit_stock_defer end),
       all_exact_and_grounded:all($members[]; if .admission=="take" then .outcomes[$arm].returned.original_source_exact_through_eos
          else .outcomes[$arm].explicit_stock_defer and .outcomes[$arm].returned.exact_through_eos end)})})) as $quartets |
{conversations:(.rows|length),
 rows_by_admission:(.rows|group_by(.expected_admission)|map(. as $rows | {admission:.[0].expected_admission,
    results:each_arm($arms;. as $arm|stats($rows;$arm)),effects:deltas($treatment;$rows)})),
 rows_by_placement:(.rows|group_by([.placement,.wrapper,.expected_admission])|map(. as $rows |
    {placement:.[0].placement,wrapper:.[0].wrapper,admission:.[0].expected_admission,
     results:each_arm($arms;. as $arm|stats($rows;$arm)),effects:deltas($treatment;$rows)})),
 pairs_by_placement:(.pairs|group_by([.placement,.axis,.subtype])|map(. as $pairs |
    {placement:.[0].placement,axis:.[0].axis,subtype:.[0].subtype,
     results:each_arm($arms;. as $arm|
       {pairs:($pairs|length), strict:n($pairs;.results[$arm].strict_flip),
        both_returned_eos_exact:n($pairs;.results[$arm].both_exact_through_eos),
        both_returned_eos_and_grounded_exact:n($pairs;.results[$arm].both_exact_through_eos and .results[$arm].both_expected_grounded_replies_authenticated)})})),
 pairs_by_family:.grouped_pairs,
 pairs_pooled:(.pooled_pairs|map({axis,subtype,results})),
 quartets:(if ($quartets|length)==0 then [] else
    if ($quartets|length)!=128 then error("unregistered ordinary quartet count") else
    [($quartets|group_by(.wrapper))[],($quartets|group_by([.family,.wrapper]))[]] | map(. as $groups |
      {family:(map(.family)|unique|if length==1 then .[0] else null end),wrapper:.[0].wrapper,
       results:each_arm($arms;. as $arm|{groups:($groups|length),strict:n($groups;.results[$arm].strict),
          all_exact_and_grounded:n($groups;.results[$arm].all_exact_and_grounded)})}) end end),
 exposure_gate:each_arm($treatment;. as $arm | $readback |
    if (.rows|length)==16 then {all_retained:all(.rows[]; .results[$arm].reached and
      .results[$arm].earlier.stop=="eos" and .results[$arm].returned.exact_through_eos and .results[$arm].signed_stock_payload_equal)}
    else {quoted:subtype_pass("quoted";$arm),negated:subtype_pass("negated";$arm),
          first_role:axis_pass("role";$arm),ending:axis_pass("release";$arm)} end)}
