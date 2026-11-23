def need($ok; $message): if $ok then . else error($message) end;

($blind[0] | INDEX(.id)) as $blind
| ($refs[0] | INDEX(.id)) as $refs
| ($sources[0] | INDEX(.id)) as $sources
| ($live | INDEX(.id)) as $live
| $packet[0].rows[]
| . as $row
| .id as $id
| $blind[$id] as $b
| $sources[$id].job as $job
| $sources[$id].home as $home
| $live[$id] as $w
| $b.first_differing_offset as $offset
| .prompt as $tape
| 4 as $job_user_start
| ($w.assistant_bounds[0]-6) as $job_user_end
| need($tape[:$job_user_start] == [0,55,2728,28] and
       $job_user_start < $job.entry_start and $job.period_at < $job_user_end and
       $w.current_user_bounds[0] < $home.entry_start and $home.period_at < $w.current_user_bounds[1] and
       $row.job_entry_start == $job.entry_start and $row.home_entry_start == $home.entry_start and
       $job.entry_start == $job.value_start and $home.entry_start == $home.value_start and
       $job.value_end == $job.period_at and $home.value_end == $home.period_at and
       $job.standalone_space == false and $home.standalone_space == false and
       $tape[$job.entry_start:$job.period_at] == $job.ids and
       $tape[$home.entry_start:$home.period_at] == $home.ids and
       $tape[$job.period_at] == 16 and $tape[$home.period_at] == 16 and
       $job.ids == $b.job_ids and $job.ids == $refs[$id].job[3:-1] and
       $home.ids == $b.home_ids and $home.ids == $refs[$id].home[3:-1] and
       $job.ids[0] == $b.token and $home.ids[0] == $b.token and
       $job.ids[:$offset] == $home.ids[:$offset] and $job.ids[$offset] != $home.ids[$offset];
       "invalid two-address lexical value witness for "+$id)
| {id:$id,token:$b.token,piece:$b.piece,first_differing_offset:$offset,
   prior_user_bounds:[$job_user_start,$job_user_end],current_user_bounds:$w.current_user_bounds,
   assistant_live:$w.assistant_live,
   job:{address:$job.entry_start,period:$job.period_at,ids:$job.ids,at_divergence:$job.ids[$offset]},
   home:{address:$home.entry_start,period:$home.period_at,ids:$home.ids,at_divergence:$home.ids[$offset]}}
