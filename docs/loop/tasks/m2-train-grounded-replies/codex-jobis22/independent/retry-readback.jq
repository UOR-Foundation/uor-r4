def raw_step:
  if .==null then null else {index,emitted,source,incoming_cursor,lookup_cursor,entry,action,form} end;
def pass($p):
  ($p.job_is.event.index // null) as $target |
  {terminal:$p.terminal,discarded:$p.discarded,empty_read:$p.empty_read,
   unresolved:$p.unresolved_missed,target:$target,
   first_unresolved:(first($p.miss_events[]? | select(.resolution=="unresolved")) // null),
   target_status:($p.job_is.event.status // "boundary_miss"),
   target_emission:(if $target==null then null else $p.steps[$target]|raw_step end),
   value_emission:(if $target==null then null else $p.steps[$target+1]|raw_step end),
   first_steps:[$p.steps[:4][]|raw_step]};
($native[0]|INDEX(.id)) as $n |
($score[0]|INDEX(.id)) as $readback |
[.[] | .id as $id |
 .baseline.passes as $passes | $n[$id].baseline.passes as $native_passes |
 select(($passes|length)>($native_passes|length)) |
 {id:$id,intent:$readback[$id].intent,ending:$readback[$id].ending,
  pair:$readback[$id].pair,
  native:[ $native_passes[] | pass(.) ], supplied:[ $passes[] | pass(.) ],
  first_wrong:$readback[$id][$arm][0].first_wrong,
  retained_first_wrong:$readback[$id][$arm][-1].first_wrong}] as $added |
{arm:$arm,n_added:($added|length),
 reasons:($added | group_by([.supplied[0].first_unresolved.index-.supplied[0].target,
  .supplied[0].first_unresolved.form,.supplied[0].first_unresolved.resolution,.supplied[0].first_unresolved.dependency.kind,
  .supplied[0].terminal,.supplied[-1].terminal,.supplied[-1].target_status]) |
  map({n:length,offset_after_target:(.[0].supplied[0].first_unresolved.index-.[0].supplied[0].target),
    trace:.[0].supplied[0].first_unresolved,
    first_terminal:.[0].supplied[0].terminal,retained_terminal:.[0].supplied[-1].terminal,
    retained_target_status:.[0].supplied[-1].target_status,
    example:(sort_by(.id)|first)}))}
