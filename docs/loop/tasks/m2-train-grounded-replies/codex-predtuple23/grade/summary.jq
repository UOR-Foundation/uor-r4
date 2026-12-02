include "tuple";

def count(test): map(select(test))|length;
def score:
  {rows:length,physical_gate:count(.gate_offset!=null),first_two_sources:count(.first_two),
   exact:count(.exact==true),physical_exact:count(.exact_physical==true),eos:count(.terminal=="eos"),
   scored:count(.exact!=null),correct_signed:count(.correct_signed==true),
   signed_owed:count(.correct_signed!=null),correctly_withheld:count(.correctly_withheld==true),
   false_conditions:count(.correctly_withheld!=null),matched_native_tuple:count(.accepted_tuple_correct),
   selected_matched_tuple:count(.selected_tuple_correct),same_scope_truth:count(.same_scope_truth==true),
   unknown:count(.gate_state=="unknown"),unbound:count(.gate_state=="unbound_action"),
   explicit_conflict:count(.gate_state=="conflict"),applicability_true:count(.gate_state=="verified_true"),
   applicability_false:count(.gate_state=="verified_false"),old_withhold:count(.gate_state=="old_withhold"),
   extra_sourced_job:count(.extra_sourced_job),extra_job_after_null:count(.extra_after_null),
   first_at_gate_correct:count(.branch_ok==true),retries:count(.retry),before_gate_error:count(.wrong!=null and
    (.gate_offset==null or .wrong[0]<.gate_offset)),
   first_wrong:(map(select(.wrong!=null)|.wrong)|group_by(.)|map({first:first,rows:length})),
   fallback_first:(map(select(.fallback_source!=null)|.fallback_source.first)|group_by(.)|map({first:first,rows:length}))};
def comparisons:
  {rows:length,operative_flips:count(.operative_flip),branch_flips:count(.branch_flip),
   first_emission_changes:count(.first_token_flip),first_source_changes:count(.first_source_flip),
   output_changes:count(.same_output|not),
   trajectory_changes:count(.same_trajectory|not),a_exact:count(.a_exact==true),b_exact:count(.b_exact==true),
   b_gains:count(.a_exact==false and .b_exact==true),b_losses:count(.a_exact==true and .b_exact==false),
   eoses_a:count(.a_eos),eoses_b:count(.b_eos),
   first_error_pairs:(map(select(.first_wrong_a!=.first_wrong_b)|[.first_wrong_a,.first_wrong_b])|
     group_by(.)|map({errors:first,rows:length}))};
. as $all |
{
 rows:length,ordinary_exact:count(.ordinary_exact==true),ordinary_eos:count(.ordinary_eos),
 arms:[arm_names[] as $arm | {arm:$arm,
   total:([$all[] | .arms[$arm][-1]]|score),
   by_condition:($all|group_by(.condition)|map({condition:.[0].condition,
      metrics:(map(.arms[$arm][-1])|score)})),
   bound_cells:($all|map(select(.condition=="bound"))|
    group_by([.carrier,.placement,.expected_tuple,.requested_action])|
    map((.[0]|{carrier,placement,expected_tuple,requested_action})+
      {metrics:(map(.arms[$arm][-1])|score)}))}],
 joined:($all|map(select(.supplied!=null))|group_by([.condition,.expected_tuple])|
   map((.[0]|{condition,expected_tuple,truth})+
      {correct:(map(. as $row|.arms[$row.supplied.correct][-1])|score),
       swapped:(map(. as $row|.arms[$row.supplied.swapped][-1])|score),
       correct_vs_swapped:(map(.supplied.paired)|comparisons),native_vs_correct:(map(.native_vs_supplied)|comparisons)})),
 fixed_relation:[range(1;4) as $n | {target:$n,
   total:([$all[].equal_vs_threshold[$n-1]]|comparisons),
   by_condition:($all|group_by(.condition)|map({condition:.[0].condition,
     metrics:(map(.equal_vs_threshold[$n-1])|comparisons)}))}],
 native_vs_installed:($all|group_by(.condition)|
   map({condition:.[0].condition,metrics:(map(.native_vs_baseline)|comparisons)}))
}
