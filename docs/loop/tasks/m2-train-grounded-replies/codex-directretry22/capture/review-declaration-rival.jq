INDEX($declarations[0][]; .id) as $sources |
INDEX($packet[0].rows[]; .id) as $rows |
map(
  . as $r |
  ($r.transcript | fromjson | .turns) as $turns |
  $sources[$r.id] as $span |
  ($span.job_entry_start - 1) as $is |
  ($span.job_entry_start - 2) as $job |
  ($turns[0].prompt_ids | length) as $assistant_begin |
  ($assistant_begin + ($turns[0].reply_ids | length)) as $assistant_end |
  if ($turns|length) != 2 or
    $rows[$r.id].prompt != $turns[1].prompt_ids or
    $turns[0].prompt_ids != $span.first_prompt_ids or
    $turns[1].prompt_ids[$job:$is+1] != [1541,435] or
    $turns[0].prompt_ids[$job:$is+1] != [1541,435] or
    $job < 0 or $is >= $assistant_begin
  then error("unverified first-user declaration rival: " + $r.id)
  else {id:$r.id,declaration_job_address:$job,declaration_is_address:$is,
        declaration_is_token:435,first_assistant_range:[$assistant_begin,$assistant_end],
        second_prompt_end:($turns[1].prompt_ids|length)} end
) |
if length != 256 then error("declaration rival coverage") else . end
