# jq -n --slurpfile finite finite.json --slurpfile train train.json #   --slurpfile fixed fixed.json --slurpfile trows train.jsonl #   --slurpfile frows fixed.jsonl -f dashboard.jq
def stats:
  {min:min,max:max,nonzero:(map(select(.>0))|length)};
def count_axis($rows; $role; $i):
  [$rows[] | (.requested == "b" | if . then 1 else 0 end) as $requested
    | .facts_a_b[if $role==0 then $requested else 1-$requested end]
    | .adjoint_span[$i]|.positive+.negative] | stats;
def role_stats($rows; $role):
  [$rows[] | (.requested == "b" | if . then 1 else 0 end) as $requested
    | .facts_a_b[if $role==0 then $requested else 1-$requested end].update] as $updates
  | {
    adjoint_nonzero_word_ranges: [range(0;10) as $i | count_axis($rows; $role; $i)],
    signed_nonzero_parameter_word_ranges: [
      range(0;3) as $i | [$updates[].gradient_nonzero[$i]] | stats
    ],
    isolated_changed_word_ranges: [
      range(0;6) as $i | [$updates[].isolated_update[$i]] | stats
    ],
    omitted_changed_word_ranges: [
      range(0;6) as $i | [$updates[].omission_changes_full_update[$i]] | stats
    ]
  };
def same_target_changes:
  [.fact_edit_comparisons[] | select(.target_identical)]
  | {comparisons:length, both_spans_all_banks_changed:
      (map(select(.same_fact_signed_gradient_words_changed | all(.[]; all(.[]; .>0))))|length)};
def survival($rows):
  {
    all_source_tokens_have_credit_in_every_signed_adjoint_axis_and_parameter_bank:
      all($rows[]; all(.facts_a_b[]; all(.tokens[];
        (.adjoint_nonzero | del(.[7]) | all(.[]; .>0))
        and (.parameter_nonzero | all(.[]; .>0))))),
    all_preterminal_positions_have_incoming_carry_credit:
      all($rows[]; all(.position_words_nonzero_from_bos[0:-1][]; .[0] > 0)),
    all_positions_have_gated_bound_credit:
      all($rows[]; all(.position_words_nonzero_from_bos[]; .[2] > 0))
  };
def later_fact_larger:
  . as $q
  | all(range(0;3); . as $i
    | $q.question_a_own_rival_l1[1][$i] > $q.question_a_own_rival_l1[0][$i]
    and $q.question_b_own_rival_l1[0][$i] > $q.question_b_own_rival_l1[1][$i]);
{
  schema:"uor-r4.4410-fact-credit-dashboard/1",
  adjoint_axes:$train[0].adjoint_axes,
  parameter_banks:["key","value","query"],
  parameter_slices:$train[0].parameter_slices,
  finite: {qualified:$finite[0].cohort_result.qualified, arithmetic:$finite[0].arithmetic},
  train: {
    lanes:$train[0].lanes,
    all_four_reachability_strata_pass:$train[0].cohort_result.pass_all_four_true_strata,
    by_stratum:$train[0].cohort_result.by_stratum,
    by_wording:$train[0].cohort_result.by_wording,
    arithmetic:$train[0].arithmetic,
    survival:survival($trows),
    requested:role_stats($trows;0), rival:role_stats($trows;1),
    batch_requested_rival_updates:$train[0].batch_requested_rival_updates,
    same_target_edits:($train[0].cohort_result|same_target_changes)
  },
  fixed: {
    lanes:$fixed[0].lanes,
    arithmetic:$fixed[0].arithmetic,
    survival:survival($frows),
    requested:role_stats($frows;0), rival:role_stats($frows;1),
    same_target_edits:($fixed[0].cohort_result|same_target_changes),
    question_pairs:($fixed[0].cohort_result.question_comparisons|length),
    question_pairs_both_fact_gradients_changed_all_banks:
      ($fixed[0].cohort_result.question_comparisons
       | map(select(.same_fact_signed_gradient_words_changed_by_question|all(.[];all(.[];.>0)))) | length),
    question_pairs_later_b_larger_under_both_questions_all_banks:
      ($fixed[0].cohort_result.question_comparisons | map(select(later_fact_larger)) | length),
    boundary_shifts_b_minus_a:
      ($fixed[0].cohort_result.question_comparisons|map(.token_boundary_shift_b_minus_a)|unique)
  }
}
