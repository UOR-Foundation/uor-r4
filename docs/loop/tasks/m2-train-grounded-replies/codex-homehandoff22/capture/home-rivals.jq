INDEX($manifest[0][];.id) as $intent |
INDEX($refs[0][];.id) as $gold |
INDEX($homes[0][];.id) as $homes |
INDEX($jobs[0][];.id) as $jobs |
INDEX($assistants[0][];.id) as $assistants |
[.rows[] | . as $row | .id as $id |
  $intent[$id] as $label | $gold[$id] as $gold | $homes[$id] as $home |
  $jobs[$id] as $job | $assistants[$id] as $assistant |
  $row.prompt as $tokens | $home.home_value_start as $winner |
  $home.home_value_end as $period | $job.job_value_start as $job_start |
  $job.job_value_end as $job_period |
  $tokens[$winner] as $first |
  $tokens[$winner:$period+1] as $home_tokens |
  $tokens[$job_start:$job_period+1] as $job_tokens |
  [range(0;($tokens|length)) as $index |
   select($index != $winner and $tokens[$index] == $first) |
   ($index - $winner | fabs) as $distance |
   {address:$index,distance:$distance,
    inside_home_span:($index >= $winner and $index <= $period),
    segment:(if $index < $assistant.expected_source_offset then "historical_user_prefix"
          elif $index < $home.history_tokens then "historical_assistant"
          else "current_user_suffix" end)}] as $rivals |
  ($rivals | sort_by(.distance,.address) | .[0]) as $control |
  ([range(0; ($home_tokens | length)) as $i |
    select($home_tokens[$i] != $job_tokens[$i]) | $i] | first) as $disagreement |
  ([range(0; ($home_tokens | length)) as $i |
    select($home_tokens[$i] != $tokens[$control.address + $i]) | $i] | first) as $control_disagreement |
  if ($gold | keys) != ["gold","home","id","intent","job","pair","prefix","wording"] or
    $gold.intent != $label.intent or $gold.pair != $label.pair_id or
    $gold.wording != $label.wording or $gold.prefix != ($gold.job + $gold.home + $gold.job) or
    $gold.gold != ($gold.prefix + (if $gold.intent == "continue" then $gold.home else [] end) + [1]) or
    ($gold.gold | length) > 48 or
    $winner != $home.home_entry_start or $winner != $row.home_entry_start or
    $job_start != $row.job_entry_start or $winner < $home.history_tokens or
    $job_start >= $job_period or $job_period >= $assistant.expected_source_offset or
    $tokens[0:($job.first_prompt_ids | length)] != $job.first_prompt_ids or
    $home_tokens != $gold.home[3:] or $job_tokens != $gold.job[3:] or
    $home_tokens[-1] != $period_id or $job_tokens[-1] != $period_id or
    $home.home_value == $job.job_value or
    $control == null or $control.inside_home_span or $control_disagreement == null or $control_disagreement == 0 or
    $disagreement == null or $disagreement == 0 or
    ($rivals | map(select(.address == $job_start and .inside_home_span == false)) | length) != 1
  then error("independent home source, gold, or distinct historical rival mismatch: " + $id)
  else {
    id:$id,pair_id:$label.pair_id,intent:$label.intent,wording:$label.wording,
    history_tokens:$home.history_tokens,home_value:$home.home_value,job_value:$job.job_value,
    home_source_start:$winner,home_source_period:$period,home_source_tokens:$home_tokens,
    historical_job_start:$job_start,historical_job_period:$job_period,historical_job_tokens:$job_tokens,
    shared_first_token_id:$first,first_job_home_disagreement:$disagreement,
    selected_control:($control + {first_disagreement:$control_disagreement}),same_token_rivals:$rivals
  } end]
| if length != 128 or (map(.id)|unique|length) != 128 or
   (group_by(.pair_id)|length) != 64 or
   (group_by(.pair_id)|any(.[]; (map(del(.id,.intent,.same_token_rivals,.selected_control)) | unique | length) != 1))
  then error("independent source and rival pair coverage") else . end
