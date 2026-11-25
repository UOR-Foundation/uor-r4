def offsets($tokens;$needle):
  [range(0; ($tokens|length)-($needle|length)+1) as $i |
    select($tokens[$i:$i+($needle|length)]==$needle) | $i];

map(
  . as $row | .second_suffix as $tape | .units[0] as $job | .units[1] as $home |
  # The only user-side equal opener is in the competing label. The two
  # real job IDs lie within the declaration and the terminal query.
  offsets($tape;$job.opener[:2]) as $rivals |
  offsets($tape;[1541,435]+$job.body) as $declarations |
  offsets($tape;[1601,435,627,280,456,275,349,1541,33]) as $questions |
  if ($rivals|length)!=1 or ($declarations|length)!=1 or ($questions|length)!=1 then
    error("ambiguous source for " + .id)
  else
    $rivals[0] as $rival | $declarations[0] as $declare | ($questions[0]+7) as $query |
    if $job.opener!=[2997,1541,435] or $job.body[0]!=$home.body[0]
       or $job.body[1]==$home.body[1] or $query<=$rival or $rival<=$declare
       or $declare!=$job.source_start-2 or $tape[$rival:$rival+5]!=[2997,1541,259,276,305]
       or $query!=($tape|length)-8 or $tape[-6:]!=[201,35,560,652,714,28] then
      error("unexpected source identity or suffix boundary for " + .id)
    else
      {id, fact, order, wording, completion, shared_value_id:$job.body[0],
       job_value_successor_id:$job.body[1], home_value_successor_id:$home.body[1],
       declaration_job:$declare, query_job:$query, rival_opener:$rival,
       rival_ids:$tape[$rival:$rival+3], generated_target_ids:$job.opener}
    end
  end
) | if (map(.shared_value_id)|unique|length)==8 then . else error("expected eight tuple heads") end
