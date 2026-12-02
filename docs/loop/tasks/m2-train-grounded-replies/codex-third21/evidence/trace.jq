def step: if .==null then null else {index,emitted,source,form,kind,entry,action,incoming_cursor,lookup_cursor,fallback} end;
def counts: map(select(.present))|length;
def lookup: if .==null then null else {index,outcome,winner,state,forms,history,ahead,incoming_cursor,lookup_cursor,
  rows:(.rows|length),occupied:(.rows|counts),occupied_forms:[.rows[]|select(.present)|{tier,stage,form,entries}]} end;
def score: {exact,terminal,first,expected,actual,wanted:.expected_piece,got:.actual_piece,text_complete:.through_text,discarded};
($grades[0].rows|INDEX(.id)) as $g |
[.[] as $raw|$g[$raw.id] as $r|$r.arms[$policy] as $arm|$r.third_boundary as $b|
 {id:$r.id,pair:$r.pair_id,intent:$r.intent,wording:$r.wording,job:$r.job,home:$r.home,third_boundary:$b,
  home_span:$r.home_span,raw_policy:$policy,expected_at_lookup:$r.gold[$b],
  passes:[range(0;($raw.baseline.passes|length)) as $i|
   $raw.baseline.passes[$i] as $p|$arm.pass_scores[$i] as $s|$p.third_period as $t|$p.job_carry.restore_lookup as $l|
   if $l!=null and ($p.steps[$l.index-1].emitted!=16 or $l.index<=0) then error("lookup without preceding period") else . end |
   {ordinal:$i,grade:($s|score),reached:($l!=null),prior_prefix_exact:($p.reply[:$b]==$r.gold[:$b]),
    boundary:($l.index//null),observed:(if $l!=null then $p.steps[$l.index]|step else null end),
    lookup:($l|lookup),placements:$t.placements,original:($t.original_lookup|lookup),
    after:(if $l!=null then [$p.steps[$l.index+1:$l.index+10][]|step] else [] end),
    verified_events:([$p.miss_events[]|select(.certificate.outcome=="accepted")]|length),
    first_unresolved:([$p.miss_events[]|select(.resolution=="unresolved")|{index,form,entry,failure:.dependency.failure}][0]),
    wrong_step:($p.steps[$s.first//($p.steps|length)]|step),
    correct_fourth_prefix:(if $r.intent=="continue" and $p.reply[:$b]==$r.gold[:$b] then ($s.first//($r.gold|length))-$b else null end),
    fourth_source_run:(if $r.intent=="continue" and $p.reply[:$b+3]==$r.gold[:$b+3] then
      ($r.home_span[0]) as $start|[range(0;($r.home_span[1]-$start+1)) as $k|
       $p.steps[$b+3+$k] as $step|$step.source==$start+$k and $step.emitted==$raw.prompt[$start+$k]]|
       [while(length>0 and .[0];.[1:])]|length else null end)}]}]
