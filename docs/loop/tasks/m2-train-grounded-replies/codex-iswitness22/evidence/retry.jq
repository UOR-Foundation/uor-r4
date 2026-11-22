def miss: {index,form,slot,rank,tier,entry,resolution,reason:.dependency.failure,kind:.dependency.kind};
def is_scope($i):
  .index==$i and $i!=null and .form==1223 and .tier=="own" and .slot==0 and .rank==0 and
  .entry==[2,0,2,0,1085] and .dependency.kind=="pointer_stand" and .dependency.failure=="no_bound_stand";
def audit_pass($b):
 . as $p|.job_is.event as $is|
 [.miss_events[]|select(is_scope($is.index))|miss] as $targets|
 [.miss_events[]|select(.resolution=="unresolved" and (is_scope($is.index)|not))|miss] as $others|
 $b+{is_step:(if $is==null then null else ($p.steps[$is.index]|{index,action,source,emitted}) end),
      job_source:$is.job_source,witness:.is_witness,targets:$targets,other_count:($others|length),first_other:$others[0],
      first_other_step:(if ($others|length)==0 then null else
        ($p.steps[$others[0].index]|{index,action,source,emitted,incoming_cursor,lookup_cursor}) end),
      release:(.job_copy.release|if .==null then null else {source,index} end)};
($base[0]|INDEX(.id)) as $by|
map(. as $r|$by[.id] as $b|select($b!=null)|
 $b+{passes:[range(0;(.baseline.passes|length)) as $i|$r.baseline.passes[$i]|audit_pass($b.passes[$i])]})
