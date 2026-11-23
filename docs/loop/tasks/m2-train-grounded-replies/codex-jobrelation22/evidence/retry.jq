def hist:group_by(.)|map({value:.[0],n:length});
[.[] as $r|$r.baseline.passes|to_entries[]|.key as $i|.value as $p|
 $p.role_handoff.release.index as $release|select($release!=null and $p.role_handoff.key_recovery.consumed_token!=null)|
 $p.role_handoff.job_period.index as $end|
 [$p.miss_events[]|select(.resolution=="unresolved")|{index,form,tier,entry,cause:.dependency.failure,
 when:(if .index<=$release then "before" elif $end!=null and .index<=$end then "during job copy" else "after entry" end),
 emitted_action:$p.steps[.index].action}] as $miss|
 {id:$r.id,attempt:$i,discarded:$p.discarded,release:$release,period:$end,n:($miss|length),
  unresolved:$p.unresolved_missed,terminal:$p.terminal,misses:$miss,
  exclusively_copy:(($miss|length)>0 and all($miss[];.when=="during job copy" and .emitted_action=="role_job_copy"))}]|
{groups:[group_by(.attempt)[]|{attempt:first.attempt,n:length,flags:map([.discarded,.unresolved,.exclusively_copy])|hist,
 misses:map(.misses[]|[.when,.form,.tier,.entry,.cause,.emitted_action])|hist}],example:.[0]}
