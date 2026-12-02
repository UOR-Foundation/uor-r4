($g[0]|INDEX(.id)) as $gs|($m[0]|INDEX(.id)) as $ms|
[.[]|. as $r|$gs[.id] as $g|select($g.intent==$intent)|.baseline.passes[0] as $p|
 {id,pair:$g.pair,ending:$g.ending,intent:$g.intent,wording:$g.wording,job:$ms[.id].job_value,home:$ms[.id].home_value,
  retry:((.baseline.passes|length)>1),form_winner:($p.steps[1]|{index,action,form,form_index,entry,emitted,source}),
  form_event:[$p.miss_events[]|select(.index==1 and .form==123)|{index,form,form_index,rank,slot,entry,reason:.dependency.failure,resolution}],
  value_entry:$p.job_copy.first_source,reads:$p.job_copy.reads,release:$p.job_copy.release,
  evidence:$p.direct_retry_evidence,
  unresolved:[$p.miss_events[]|select(.resolution=="unresolved")|{index,form,entry,reason:.dependency.failure}]}]|
group_by([.ending,.intent,.retry])|map(min_by(.pair))
