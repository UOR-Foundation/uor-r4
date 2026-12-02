def step: if .==null then null else {index,token:.emitted,source,form,entry,action,kind,lookup_cursor,incoming_cursor,fallback,proposal_id:.stock_token,proposal_source:.stock_source} end;
def score: {first,expected,actual,wanted:.expected_piece,got:.actual_piece,exact,text_complete:.through_text,terminal,discarded};
($grades[0].rows|INDEX(.id)) as $grades_by_id|($jobs[0]|INDEX(.id)) as $job_by_id |
[.[] as $packet|$grades_by_id[$packet.id] as $m|$job_by_id[$packet.id] as $j|
 $m.home_span as [$start,$end] |
 {id:$m.id,pair:$m.pair_id,wording:$m.wording,intent:$m.intent,job:$m.job,home:$m.home,policy:$policy,
  third_boundary:$m.third_boundary,job_span:[$j.job_entry_start,$j.job_value_end],home_span:$m.home_span,
  expected_sources:[range($start;$end+1)],expected_ids:$packet.prompt[$start:$end+1],
  passes:[range(0;($packet.baseline.passes|length)) as $i |
   $packet.baseline.passes[$i] as $p|$m.arms[$policy].pass_scores[$i] as $s|
   $p.third_period.original_lookup.index as $b |
   ($b!=null and $p.third_period.actual_token==617 and $p.reply[$b:$b+3]==[617,2097,315]) as $open |
   (if $open then [range($start;$end+1) as $addr|$p.steps[$b+3+$addr-$start] as $t|
     {offset:($b+3+$addr-$start),expected_address:$addr,expected_id:$packet.prompt[$addr],actual:($t|step)}] else [] end) as $vs |
   {ordinal:$i,grade:($s|score),third:$b,third_token:$p.third_period.actual_token,opened:$open,
    third_prefix_correct:(if $b!=null then $b==$m.third_boundary and $p.reply[:$b]==$m.gold[:$b] else null end),
    second_value_source:$p.home_entry.actual_source,
    second_addresses:(if $p.home_entry.rebased then [$p.steps[$p.home_entry.index:($p.home_entry.index+$end-$start+1)][]|.source] else [] end),
    third_job_addresses:(if $p.job_carry!=null then [$p.steps[$p.job_carry.anchor_index+3:($p.job_carry.anchor_index+4+$j.job_value_end-$j.job_entry_start)][]|.source] else [] end),
    fourth_span:$vs,
    correct_values:(if $open then all($vs[];.actual.token==.expected_id) else null end),
    correct_addresses:(if $open then all($vs[];.actual.token==.expected_id and .actual.source==.expected_address) else null end),
    sourced_tokens:([$vs[]|select(.actual.source==.expected_address and .actual.token==.expected_id)]|length),
    after_period:(if $open then $p.steps[$b+3+($end-$start+1)]|step else null end),
    fourth_observer:($p.fourth_home.span|if .==null then null else {start,turn_end,status:.stop,period_index,period_source,release_index,actions:[.events[].copy_action]} end),
    fourth_release:($p.fourth_home.eos_release|if .==null then null else {index:.lookup.index,outcome:.lookup.outcome,
      state:.lookup.state,winner:.lookup.winner,form,status,right,wrong,entry,overlay_won,actual_token,actual_source} end),
    first_unresolved:([$p.miss_events[]|select(.resolution=="unresolved")|{index,form,entry,failure:.dependency.failure}][0])}]}]
