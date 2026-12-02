def n(f): map(select(f))|length;
def sites: [.[].sites[]];
def causes: group_by(.cause) | map({cause:.[0].cause,steps:length,
  copied_from_current_user:n(.at_user_fallback_address),
  writer_address_from_current_user:n(.at_user_writer_address),
  agreement_with_current_user:n(.at_user_row_copy_agree),
  copy_candidate_from_original_assistant:n(.ladder.copy_is_original_assistant_in),
  copy_candidate_from_current_user:n(.ladder.copy_is_expected_user)});
group_by([.cohort,.intent]) | map(
  {cohort:.[0].cohort,intent:.[0].intent,rows:length} as $group |
  [.[] | .passes[]] | group_by(.discarded) | map(
    $group + {discarded:.[0].discarded,passes:length,opened:n(.opened),arrived:n(.arrived),
      home_surface:n(.home_surface),full_writer_address:n(.full_writer_address),
      full_fallback_copy:n(.full_fallback_copy),full_current_user_copy:n(.full_current_user_copy),
      all_current_user_including_agreement:n(.all_current_user_including_agreement),
      preceding_in:(map(select(.opened and .arrived))|sites|map(select(.site=="in"))|causes),
      after_matching_period:(map(select(.home_surface))|sites|map(select(.site=="after_period"))|
        group_by([.observed,.expected,.cause])|map(.[0] as $first|{observed:$first.observed,user_after_period:$first.expected}+((causes)[0]))),
      value_through_period:(map(select(.opened and .arrived))|sites|map(select(.site=="home"))|causes)
    })) | add
