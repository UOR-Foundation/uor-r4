def brief:
 if .==null then null else {index,emitted,source,incoming_cursor,lookup_cursor,action,kind,entry,form} end;
def actual($p;$n): ($p.steps[$n] // ($p.exhaustion|select(.index==$n)) // null);
def detail($base;$g):
 . as $p|$base.value_index as $v|(if $v==null then null else $v+1 end) as $t|
 $base+{expected_value_span:$g.job[3:],expected_second:$g.job[4],decision_index:$t,
  repeat_period_index:(if $v==null then null else $v+($g.job|length)-4 end),
  target:(if $t==null then null else actual($p;$t)|brief end),
  trajectory:(if $t==null then [] else [.steps[$v:($v+($g.job|length)-3)][]|brief] end),
  next_lookup:(if $t==null then null else
      (first(.job_carry.decisions[]|select(.index==$t+1)|.lookup) // null) as $l|
      {step:(actual($p;$t+1)|brief),winner:$l.winner} end),
  before_retry:(first(.miss_events[]|select(.resolution=="unresolved")|{index,form,entry,reason:.dependency.failure}) // null)};
($base[0]|INDEX(.id)) as $bs|($gold[0]|INDEX(.id)) as $gs|
map(. as $r|$bs[.id] as $b|select($b!=null)|
 if (.baseline.passes|length)!=($b.passes|length) then error("pass count") else . end|
 $b+{passes:[range(0;($r.baseline.passes|length)) as $i |$r.baseline.passes[$i]|detail($b.passes[$i];$gs[$r.id])]})
