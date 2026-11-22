def step: if .==null then null else {index,kind,form,form_index,entry,emitted,source,incoming_cursor,lookup_cursor,action,
 global_or_effective_history:.raw[6:14],proposal_token:.proposal_raw[22],proposal_source:.proposal_raw[21]} end;
($grades[0].rows|INDEX(.id)) as $m | ($spans[0]|INDEX(.id)) as $spans |
[.[] as $r | $m[$r.id] as $g| $spans[$r.id] as $j | $g.arms[$policy] as $s |
 $r.baseline.passes[-1] as $p | $p.home_release_lookup as $l | $g.home_boundary as $k |
 {id:$r.id,intent:$g.intent,pair:$g.pair_id,wording:$g.wording,job:$g.job,home:$g.home,
 home_boundary:$k,terminal:$p.terminal,pass_count:($r.baseline.passes|length),through_home:$s.through_home,
 home_fully_addressed:$s.full_addressed_span,first:$s.first,actual:$s.actual_piece,expected:$s.expected_piece,
 exhausted_decision:$p.exhaustion,job_original_interval:[$j.job_entry_start,$j.job_value_end],
 home_boundary_read:(if $l==null then null else {index:$l.index,forms:$l.forms,ahead:$l.ahead,winner:$l.winner,outcome:$l.outcome} end),
 third_steps:(if $l==null then [] else [$p.steps[$l.index:][]|step] end),job_carry:($p.job_carry|if .==null then null else
   {policy,anchor_index,form,anchor_token,anchor_source,anchor_global_history_after,anchor_local_history_after,
    form_only,local_history_enabled,end,restored:(.restore_lookup|if .==null then null else {index,forms,history,outcome,winner} end),
    decisions:[.decisions[]|{index,effective_history,global_history_before,local_history_before,emitted_token,emitted_source,
     q:(.lookup|{index,history,forms,ahead,outcome,winner,rows_queried:(.rows|length),populated:[.rows[]|select(.present)|{tier,form,stage,entries}]})}]} end),
 third_job_prefix:(if ($s.through_home and $p.reply[$k:$k+3]==[2997,1541,435]) then
     [range(0; $j.job_value_end-$j.job_entry_start+1) as $i |
      {index:($k+3+$i),wanted:$r.prompt[$j.job_entry_start+$i],wanted_source:($j.job_entry_start+$i),observed:($p.steps[$k+3+$i]|step)}]
     else [] end)}]
