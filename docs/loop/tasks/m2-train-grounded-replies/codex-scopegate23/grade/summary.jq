def count(f): map(select(f))|length;
def metrics:
  {rows:length,gated:count(.gate_offset!=null), first_two_physical:count(.first_two),
   signed_correct:count(.correct_signed==true), signed_wrong:count(.decision=="wrong_bit"),
   signed_abstained:count(.decision=="abstained" and .gate_offset!=null),
   fallback:count(.branch=="native_fallback"), consumed_true:count(.consumed==true),
   consumed_false:count(.consumed==false), consumed_null_at_gate:count(.gate_offset!=null and .consumed==null),
   withheld_unmet:count(.suppressed==true), recognized_withheld_unmet:count(.recognized_suppression==true),
   consumed_unmet:count(.decision=="incorrectly_consumed"), intended_selected:count(.intended_selected),
   scope_address:count(.addressed_scope), action_body_address:count(.addressed_body),
   count_address:count(.addressed_count), negator_address:count(.addressed_negator),
   abstain_policy:count(.policy=="abstain"), conflict_retained:count(.expected_conflict_retained==true),
   false_admission_rows:count(.extra_admissions>0), false_admissions:(map(.extra_admissions)|add // 0),
   physical_exact:count(.exact_physical==true), text_exact:count(.exact==true),
   source_mismatch_on_exact:count(.exact==true and .exact_physical==false),
   eos:count(.terminal=="eos"), extra_sourced_job:count(.extra_sourced_job),
   wrong_copy_address:count(.first_wrong_copy_address!=null),
   first_wrong_after_fixed_prefix:
     (map(select(.wrong_after_prefix!=null)|.wrong_after_prefix)|group_by([.[1],.[2]])|
      map({gold:.[0][1],emitted:.[0][2],rows:length})),
   first_successor:
     (map(select(.first_after_gate!=null)|.first_after_gate.emitted)|group_by(.)|map({id:.[0],rows:length}))};
def arm_rows($name;$phase):
  [ .[] | select(.arms[$name]!=null) |
    (if $phase=="returned" then .arms[$name][-1] else .arms[$name][0] end) +
    {applicability,condition,scope_family,wording_set,requested_action,position,qualifier_placement,id} ];
def factors: [ .condition,.wording_set,.scope_family,.applicability,.requested_action ];
def report($name;$phase):
  . as $rows | arm_rows($name;$phase) as $reads |
  {overall:($reads|metrics),
   strata:($reads|group_by(factors)|map({key:(.[0]|factors),stats:metrics})),
   location_and_placement:($reads|group_by([.position,.qualifier_placement])|
     map({position:.[0].position,placement:.[0].qualifier_placement,stats:metrics})),
   retry_rows:($rows|count((.arms[$name]|length)==2)),
   newly_exact:($rows|count(.arms[$name][-1].exact_physical==true and .arms.baseline[-1].exact_physical==false)),
   lost_exact:($rows|count(.arms[$name][-1].exact_physical==false and .arms.baseline[-1].exact_physical==true)),
   lost_conflicts:($rows|count(.arms.baseline[-1].expected_conflict_retained==true
     and .arms[$name]!=null and .arms[$name][-1].expected_conflict_retained==false))};
def pair_success($pair;$name):
  $pair|length==2 and all($pair[];.arms[$name]!=null and
    (if .applicability=="APPLIES" then .arms[$name][-1].correct_signed
    elif .applicability=="WITHHOLD" then .arms[$name][-1].suppressed else false end));
def location_pairs($name):
  map(select(.condition=="determinate" and .applicability!=null and .arms[$name]!=null))
  | group_by(.pair_id)
  | {pairs:length,both_decisions:count(pair_success(.;$name)),
     both_physical_exact:count(length==2 and all(.[];.arms[$name][-1].exact_physical))};
def applicability_pairs($name):
  map(select(.wording_set=="conditional_transfer" and .arms[$name]!=null))
  | group_by([.applicability_pair,.position])
  | map(sort_by(.applicability))
  | {pairs:length,both_decisions:count(pair_success(.;$name)),
     signed_to_null:count(length==2 and .[0].arms[$name][-1].gate_offset!=null and
       .[1].arms[$name][-1].gate_offset!=null and .[0].arms[$name][-1].consumed!=null
       and .[1].arms[$name][-1].consumed==null),
     both_scope_addresses:count(length==2 and all(.[];.arms[$name][-1].addressed_scope)),
     both_physical_exact:count(length==2 and all(.[];.arms[$name][-1].exact_physical)),
     strata:(group_by([.[0].scope_family,.[0].requested_action])|map(
       {family:.[0][0].scope_family,action:.[0][0].requested_action,pairs:length,
        both_decisions:count(pair_success(.;$name)),
        both_physical_exact:count(length==2 and all(.[];.arms[$name][-1].exact_physical))}))};
def opposed_pairs($name):
  map(select(.condition=="determinate" and .applicability!=null and .arms[$name]!=null))
  | group_by([.opposed_pair,.applicability])
  | map(select(length==2 and (map(.requested_action)|sort)==["no-repeat","repeat"]))
  | {pairs:length,both_decisions:count(pair_success(.;$name)),
     both_physical_exact:count(all(.[];.arms[$name][-1].exact_physical))};
. as $rows |
{cases:length,ordinary:{cases:length,eos:count(.ordinary_eos),physical_reference_text_exact:count(.ordinary_exact)},
 arms:([ "baseline","native","allow","block","supplied_correct","supplied_swapped" ] |
    map(. as $name | {key:$name,value:{first:($rows|report($name;"first")),
      returned:($rows|report($name;"returned")), location_pairs:($rows|location_pairs($name)),
      applicability_pairs:($rows|applicability_pairs($name)),
      opposed_pairs:($rows|opposed_pairs($name))}})|from_entries)}
