INDEX($job[0][]; .id) as $job_by_id |
INDEX($home[0][]; .id) as $home_by_id |
INDEX($dispatch[0].rows[]; .id) as $dispatch_by_id |
INDEX($manifest[0][]; .id) as $manifest_by_id |
map(
  . as $triplet |
  [$triplet.continue, $triplet.near, $triplet.away] as $places |
  [$places[] | $job_by_id[.id] | del(.id)] as $jobs |
  [$places[] | $home_by_id[.id]] as [$stop, $near, $away] |
  ($triplet.away.insertion.token_ids | length) as $shift |
  ($manifest_by_id[$triplet.continue.id].answer) as $first_two |
  ($manifest_by_id[$triplet.continue.id].first_sentence) as $first_sentence |
  {equal_job_spans: ($jobs | unique | length == 1),
   exact_shifted_home_spans: (
     $stop.home_entry_start == $near.home_entry_start and
     $stop.home_value_start == $near.home_value_start and
     $stop.home_value_end == $near.home_value_end and
     $stop.home_entry_start + $shift == $away.home_entry_start and
     $stop.home_value_start + $shift == $away.home_value_start and
     $stop.home_value_end + $shift == $away.home_value_end and
     $stop.home_entry_text == $near.home_entry_text and $stop.home_entry_text == $away.home_entry_text
   ),
   verified_actual_period_lookahead: (all($places[];
     . as $place |
     $home_by_id[.id].home_value_end == .home_period_prompt_token and
     ($dispatch_by_id[.id].prompt | .[$place.home_period_prompt_token] == $place.home_period_id and
       .[$place.home_period_prompt_token + 1] == $place.home_next_id)
   )),
   shared_first_two_answers: (
     $manifest_by_id[$triplet.near.id].answer == $first_two + $first_sentence and
     $manifest_by_id[$triplet.away.id].answer == $first_two + $first_sentence
   )}
) |
{matched_triplets:length,
 equal_job_spans:([.[]|select(.equal_job_spans)]|length),
 exact_shifted_home_spans:([.[]|select(.exact_shifted_home_spans)]|length),
 verified_actual_period_lookahead:([.[]|select(.verified_actual_period_lookahead)]|length),
 shared_first_two_answers:([.[]|select(.shared_first_two_answers)]|length)} |
if all(.[]; . == 64) then . else error(tostring) end
