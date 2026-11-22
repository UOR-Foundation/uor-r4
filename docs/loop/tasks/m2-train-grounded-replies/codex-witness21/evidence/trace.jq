def compact_step: if .==null then null else {index,emitted,source,kind,form,entry,action,attempt_source} end;
def mismatch: {offset:.first,expected,actual,wanted:.expected_piece,got:.actual_piece};
def unresolved: [.miss_events[]|select(.resolution=="unresolved")|{index,form,entry,failure:.dependency.failure}];
($grades[0].rows|INDEX(.id)) as $g | ($spans[0]|INDEX(.id)) as $job |
[.[] as $packet | $g[$packet.id] as $r | $r.arms[$policy] as $s |
 $packet.baseline.passes[0] as $p | $packet.baseline.passes[-1] as $last |
 $s.pass_scores[0] as $f | $p.job_carry.anchor_index as $h | $job[$packet.id] as $j |
 (if $h==null then null else $p.steps[$h+3] end) as $v |
 (if $v==null then [] else [$p.miss_events[]|select(.index==$v.index and .form==1223 and .entry==[2,7,4,0,268] and .dependency.failure=="no_bound_stand")] end) as $targets |
 {id:$r.id,pair:$r.pair_id,wording:$r.wording,intent:$r.intent,job:$r.job,home:$r.home,
 anchor:$h,home_boundary:$r.home_boundary,repeat_text_end:($r.gold|length)-1,
 passes:($packet.baseline.passes|length),discarded:$p.discarded,
 first_pass:($f|mismatch),returned:($s|mismatch),
 exact_first:$f.exact,exact_returned:$s.exact,through_text_first:$f.through_text,through_text_returned:$s.through_text,
 terminal:$s.terminal,source_interval:[$j.job_entry_start,$j.job_value_end],
 first_value:($v|compact_step),
 earlier_latch:([$p.steps[]|select(.action=="entry_latch")|compact_step][0]),
 sourced_through_repeated_period:(if $h==null then null else all(range(0;$j.job_value_end-$j.job_entry_start+1);
 . as $i |$p.steps[$h+3+$i] as $w |$w.source==$j.job_entry_start+$i and $w.emitted==$packet.prompt[$j.job_entry_start+$i]) end),
 aliases:(if $v==null then [] else [range(0;($packet.prompt|length)) as $i|select($i!=$v.source and $packet.prompt[$i]==$v.emitted)|$i] end),
 target_events:[$targets[]|{index,form,entry,resolution,decision:.decision.action,witness:.decision.witness,certificate}],
 unresolved_first:($p|unresolved),unresolved_retained:($last|unresolved),
 restored_lookup:($p.job_carry.restore_lookup|if .==null then null else {index,outcome,winner} end)}
]
