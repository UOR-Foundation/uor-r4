INDEX($manifest[0][]; .id) as $labels |
INDEX($job[0][]; .id) as $jobs |
INDEX($home[0][]; .id) as $homes |
INDEX($openers[0][]; .id) as $openers |
INDEX($gold[0][]; .id) as $refs |
[.rows[] | . as $row | .id as $id |
  $labels[$id] as $label |
  $jobs[$id] as $job |
  $homes[$id] as $home |
  $openers[$id] as $opener |
  $refs[$id] as $ref |
  $row.prompt as $tokens |
  ($tokens|length)-8 as $terminal |
  $vocab[0].model.vocab as $ids |
  $job.job_entry_start as $job_start |
  $job.job_value_end as $job_period |
  $home.home_entry_start as $home_start |
  $home.home_value_end as $home_period |
  [$terminal,$terminal+1] as $ending_span |
  if $tokens[$terminal] != $ids["Ġ"+$label.ending] or $tokens[$terminal+1] != $ids["?"] or
    ($tokens[$job_start:$job_period+1] != $ref.job[3:]) or
    ($tokens[$home_start:$home_period+1] != $ref.home[3:]) or
    ($tokens[$opener.expected_source_offset:$home.history_tokens] != $opener.original_reply_tokens)
  then error("terminal, role span or reference mismatch for "+$id)
  else {
    id:$id, ending:$label.ending, question:$label.question,
    terminal_token:$tokens[$terminal], terminal_address:$terminal, question_mark_address:$ending_span[1],
    historical_prompt_through_assistant_prefix_range:[0,$opener.expected_source_offset],
    assistant_reply_range:[$opener.expected_source_offset,$home.history_tokens],
    current_user_range:[$home.history_tokens,$terminal+2],
    assistant_prefix_range:[$terminal+2,($tokens|length)],
    job_start:$job_start, job_value_start:$job.job_value_start, job_period:$job_period, job_tokens:$tokens[$job_start:$job_period+1],
    home_start:$home_start, home_value_start:$home.home_value_start, home_period:$home_period, home_tokens:$tokens[$home_start:$home_period+1],
    same_token_home_rivals:[range(0;($tokens|length)) as $p |
      select(($p < $home_start or $p > $home_period) and $tokens[$p] == $tokens[$home_start]) | $p],
    same_token_home_value_rivals:[range(0;($tokens|length)) as $p |
      select(($p < $home_start or $p > $home_period) and $tokens[$p] == $tokens[$home.home_value_start]) | $p],
    same_token_job_rivals:[range(0;($tokens|length)) as $p |
      select(($p < $job_start or $p > $job_period) and $tokens[$p] == $tokens[$job_start]) | $p]
  } end]
