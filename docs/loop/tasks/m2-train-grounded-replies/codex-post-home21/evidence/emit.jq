($grades[0].rows|INDEX(.id)) as $g |
[.[] as $r | $r.baseline.passes[-1] as $p | $p.home_release_lookup as $q | $g[$r.id] as $s | $s.arms[$policy] as $a |
 {id:$r.id,intent:$s.intent,pair_id:$s.pair_id,wording:$s.wording,reached_home:($q!=null),
  release:(if $q==null then null else {index:$q.index,mask:$q.state,history:$q.history,ahead:$q.ahead,forms:$q.forms,
    old_forms:$q.original_forms,outcome:$q.outcome,winner:$q.winner,empty:$q.empty_read,
    present:[$q.rows[]|select(.present)|{stage,tier,form,form_index,history,tail,empty,entries}],
    emitted:$p.steps[$q.index].emitted,source:$p.steps[$q.index].source} end),
  terminal:$p.terminal,exhaustion:$p.exhaustion,probe:$p.post_home_probe,correct_home_source:$a.full_addressed_span,wrong:$a.wrong_step,
  third_steps:(if $q==null then [] else [$p.steps[$q.index:($q.index+9)][] |
     {index,emitted,source,form,entry,kind,incoming_cursor,lookup_cursor,action}] end)}]
