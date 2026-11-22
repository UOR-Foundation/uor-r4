($gold[0]|INDEX(.id)) as $gs|
[.[]|. as $r|$gs[.id] as $g|select($g.intent==$intent)|
 .baseline.passes[0] as $p|$p.job_is.event.index as $is|
 {id:$r.id,ending:$g.ending,intent:$g.intent,events:[
  $p.miss_events[]|select(.resolution=="unresolved")|. as $miss|
  ($p.steps[.index] // $p.exhaustion) as $step|
  {index,relative:(if $is==null then null else .index-$is end),form,tier,slot,rank,entry,
   reason:.dependency.failure,action:$step.action,source:$step.source,emitted:$step.emitted}]}]
