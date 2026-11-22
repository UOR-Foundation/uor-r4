def slim: if .==null then null else {index,kind,form,entry,source,emitted,incoming_cursor,lookup_cursor,action} end;
($grades[0].rows|INDEX(.id)) as $g|($spans[0]|INDEX(.id)) as $js |
[.[] as $row |$g[$row.id] as $r|$r.arms[$policy] as $a|$js[$row.id] as $s|
 {id:$r.id,intent:$r.intent,pair:$r.pair_id,wording:$r.wording,first:$a.first,exact:$a.exact,
   passes:[range(0;($row.baseline.passes|length)) as $i | $row.baseline.passes[$i] as $p |
   $a.pass_scores[$i] as $v | $p.job_carry as $c |
   ([$p.miss_events[]|select(.resolution=="unresolved")][0]) as $miss |
   {ordinal:$i,discarded:$p.discarded,empty_read:$p.empty_read,unresolved_missed:$p.unresolved_missed,terminal:$p.terminal,
    through_home:$v.through_home,was_armed:($c!=null),anchor:$c.anchor_index,exact:$v.exact,
    first:$v.first,wanted:$v.expected_piece,got:$v.actual_piece, relative_home:(if $v.first==null then null else $v.first-$r.home_boundary end),
    third_prefix:(if ($r.intent!="continue" and $v.through_home) then ($v.first//($r.gold|length))-$r.home_boundary else null end),
    weight_of_first_error:($v.wrong_step|slim),
    first_unresolved:(if $miss==null then null else {index:$miss.index,relative_home:$miss.index-$r.home_boundary,
      form:$miss.form,entry:$miss.entry,tier:$miss.tier,resolution:$miss.resolution,dependency:$miss.dependency,
      decision:$miss.decision|{action,expected_copy,attempt_source,witness}} end),
    carry_end:$c.end,first_successor:($c.decisions[0]|if .==null then null else {index,emitted_token,emitted_source,effective_history,forms:.lookup.forms,winner:.lookup.winner,outcome:.lookup.outcome} end),
    third_steps:(if $c==null then [] else [$p.steps[$c.anchor_index:($c.anchor_index+12)][]|slim] end),
    target_job_span:[$s.job_entry_start,$s.job_value_end],
    source_value_run:(if $c!=null and $p.reply[$c.anchor_index:$c.anchor_index+3]==[2997,1541,435] then
      [range(0;$s.job_value_end-$s.job_entry_start+1) as $i | ($p.steps[$c.anchor_index+3+$i].source==$s.job_entry_start+$i
         and $p.reply[$c.anchor_index+3+$i]==$row.prompt[$s.job_entry_start+$i])]|[while(length>0 and .[0];.[1:])]|length else 0 end)}]}]
