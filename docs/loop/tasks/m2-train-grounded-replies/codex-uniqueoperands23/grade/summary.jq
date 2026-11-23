include "tuple";

def n(predicate): map(select(predicate))|length;
def categories(value): map(value // "none")|group_by(.)|map({key:(.[0]|tostring),value:length})|from_entries;
def scores:
  {rows:length,exact_eos:n(.exact),physical_exact_eos:n(.exact_physical),eos:n(.terminal=="eos"),
   verified_two_periods:n(.first_two),retried:n(.retry),qualifier:n(.intended_qualifier),qualifier_physical:n(.qualifier_physical),
   owned_comparison:n(.intended_owned),physical_command_negator:n(.addressed_negator),
   signed_binding:n(.signed_binding),signed_correct:n(.signed_correct),
   false_recognized:n(.false_recognized),true_consumed:n(.consumed==true),false_consumed:n(.consumed==false),
   extra_after_null:n(.extra_after_null),opening_physical:n(.field_source.opening!=null),
   relation_physical:n(.field_source.relation!=null),target_physical:n(.field_source.target=="native"),
   decision_states:categories(.gate_state), selection_states:categories(.selection_status),
   accepted_selector:n(.adjudication_reached==true),
   selection_design_matches:n(.selection_matches_design==true),
   selection_design_mismatches:n(.selection_matches_design==false),
   rejected_before_selection:n(.adjudication_reached==false),
   independently_correct_pair:n(.independently_correct_unique_pair==true),
   independently_correct_tuple:n(.independently_correct_unique_tuple==true),
   accepted_candidate_witness_match:n(.declared_candidates_match==true),
   accepted_candidate_witness_mismatch:n(.declared_candidates_match==false),
   same_value_distinct_referents:n(.same_value_distinct_referents==true),
   same_value_distinct_relations:n(.same_value_distinct_relations==true),
   conflicting_relations:n(.conflicting_relations==true),
   multiplicity_abstained:n(.multiplicity_abstained==true),
   multiplicity_consumed:n(.multiplicity_abstained==false),supply:categories(.intended_address_status),structure:categories(.intended_structure),
   first_discrepancy:categories(.first_discrepancy),
   first_error:categories(if .wrong==null then null else (.wrong[0]|tostring) end)};
def for_arms($group):
  [arm_names[] as $arm|{key:$arm,value:($group|map(.arms[$arm][-1])|scores)}]|from_entries;
def comparisons:
  [.[].paired|to_entries[]]|group_by(.key)|map(
    .[0].key as $arm | map(.value) as $m |
    {key:$arm,value:($m[0]|keys|map(. as $k | {key:$k,value:($m|n(.[$k]==true))})|from_entries)}
  )|from_entries;
def describe:
  . as $rows | {rows:length,ordinary_exact:n(.ordinary_exact),ordinary_eos:n(.ordinary_eos),
    arms:for_arms($rows),
    all_attempts:([arm_names[] as $a |
      {key:$a,value:($rows|[.[].arms[$a][]]|scores)}]|from_entries),
    paired:comparisons};
def pairs($rows;$target):
  $rows | map(select(.condition=="bound" and .expected_tuple.target==$target)) | group_by(.relation_pair) |
  map((map(select(.expected_tuple.relation=="exactly"))[0]) as $eq |
      (map(select(.expected_tuple.relation=="at_least"))[0]) as $ge |
      {carrier:$eq.carrier,armed:[arm_names[] as $arm |
        ($eq.arms[$arm][-1]) as $e | ($ge.arms[$arm][-1]) as $g |
        {arm:$arm,leaves_false:($e.false_recognized==true),enters_true:($g.signed_correct==true),
         exact_false_to_true:($e.false_recognized==true and $g.signed_correct==true),
         operative_change:($e.consumed!=$g.consumed),gained_exact:($e.exact_physical==false and $g.exact_physical==true)}]});
def pair_counts:
  [.[].armed[]]|group_by(.arm)|map({key:.[0].arm,value:{
    pairs:length,leaves_false:n(.leaves_false),enters_true:n(.enters_true),exact_false_to_true:n(.exact_false_to_true),
    operative_change:n(.operative_change),gained_exact:n(.gained_exact)}})|from_entries;

. as $rows |
{total:describe,bound:(map(select(.condition=="bound"))|describe),
 cohorts:(group_by([.condition,.carrier,.expected_tuple.relation])|
   map((.[0]|{condition,carrier,relation:.expected_tuple.relation})+describe)),
 competing_relation_targets:(map(select(.condition=="competing_mixed_relation")) |
   group_by(.expected_tuple.target) | map({target:.[0].expected_tuple.target,
     alternative_results:(if .[0].expected_tuple.target==1 then {exactly:false,at_least:true}
       else {exactly:true,at_least:true} end)}
     + describe)),
 relation_pairs:[range(1;4) as $target | {target:$target,
   carriers:(pairs($rows;$target)|group_by(.carrier)|map({carrier:.[0].carrier,arms:pair_counts}))}]}
