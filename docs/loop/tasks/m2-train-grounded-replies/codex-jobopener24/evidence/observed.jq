def hist(f): map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
($ref[0].rows|INDEX(.id)) as $w |
[.rows[]|. as $row|$w[.id] as $r|.passes|to_entries[]|
  .key as $attempt | .value as $pass | $pass.job_opener_receipt as $open |
  select($open.status=="selected") | $open.successor_lookup as $next |
  if $next==null then
    if $pass.terminal=="cap" and ($pass.reply|length)==$open.index+1 then empty
    else error("missing observed successor on "+$row.id) end
  elif ($next.index!=$open.index+1 or $next.candidate_address!=$open.source+1 or
        $next.incoming_cursor!=$open.source or $next.lookup_cursor!=$open.source or
        $next.native_ceiling!=($r.prompt|length) or $r.pending!="job") then error("invalid observed state "+$row.id)
  else
    {id:$row.id,attempt:$attempt,discarded:$pass.discarded,action:$r.pending,
     job_value:$r.sources.job.value,home_value:$r.sources.home.value,
     job:[$r.sources.job.start,$r.sources.job.period],home:[$r.sources.home.start,$r.sources.home.period],
     opener_index:$open.index,opener_address:$open.source,one_read_ceiling:$open.read_ceiling,
     successor_index:$next.index,candidate_address:$next.candidate_address,
     candidate_token:($r.prompt+$pass.reply)[$next.candidate_address],cursor:$next.lookup_cursor,
     native_floor:$next.native_floor,native_ceiling:$next.native_ceiling,ahead:$next.native_ahead,
     native_next_token:$next.native_next.token,native_next_source:$next.native_next.source,
     forms:$next.effective_forms,empty_lookup:$next.empty_lookup,held_failed_read:$next.held_failed_read,
     held_winner:$next.held_winner,ladder_queried:$next.ladder_queried,ladder_winner:$next.ladder_winner,
     held_rows:$next.held_rows_at_key,
     ordinary_held_rows:$next.ordinary_held_rows_at_key,
     exhaustion:$pass.exhaustion,actual:$pass.steps[$next.index].emitted,terminal:$pass.terminal}
  end] |
{observed_attempts:length,unique_rows:(map(.id)|unique|length),
 outcome:hist([.candidate_token,.ahead,.native_next_token,.held_winner.token,.ladder_queried,.ladder_winner.token,.actual,.terminal]),
 forms:hist(.forms),read_modes:hist([.empty_lookup,.held_failed_read,.discarded]),
 examples:(group_by([.candidate_token,.ahead,.held_winner.token,.ladder_winner.token,.actual])|map(sort_by(.id,.attempt)|.[0]))}
