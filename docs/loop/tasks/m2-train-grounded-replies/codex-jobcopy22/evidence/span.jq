def short: if .==null then null else {index,action,emitted,source,incoming_cursor,lookup_cursor,entry,kind,form} end;
def decision($p;$i):
 if $i==null then null else ($p.steps[$i] // ($p.exhaustion|select(.index==$i)) // null)|short end;
def add_span($base;$g;$s):
 . as $p|$base.value_index as $v|$s.job_value_start as $begin|$s.job_period as $end|
 (if $v==null then null else $v+$end-$begin end) as $period|
 (if $v==null then [] else [.steps[$v:$period+1][]|short] end) as $span|
 ($v!=null and ($span|map(.source))==[range($begin;$end+1)] and ($span|map(.emitted))==$g.job[3:]) as $physical|
 $base+{source_begin:$begin,source_period:$end, expected_span:$g.job[3:],
  expected_period_index:$period, physical_complete:$physical, span:$span,
  copy_armed:(.job_copy!=null),copy_release:.job_copy.release, copy_reads:.job_copy.reads,
  after_period:(if $period==null then null else decision($p;$period+1) end),
  expected_after:(if $period==null then null else $g.gold[$period+1] end),
  released_into:(if $physical then decision($p;$period+1) else null end),
  third_period:(.third_period|if .==null then null else
   {policy,actual_token,actual_source,original_token,original_source,state:.state_lookup.state,
    lookup_index:.state_lookup.index,incoming:.state_lookup.incoming_cursor,winner:.state_lookup.winner} end),
  relative_to_period:(if $period!=null and $base.first_wrong!=null then $base.first_wrong.index-$period else null end)};
($base[0]|INDEX(.id)) as $bs|($gold[0]|INDEX(.id)) as $gs|($span[0]|INDEX(.id)) as $ss|
map(. as $r|$bs[.id] as $b|select($b!=null)|
 if (.baseline.passes|length)!=($b.passes|length) then error("pass count") else . end|
 $b+{passes:[range(0;($r.baseline.passes|length)) as $i|$r.baseline.passes[$i]|add_span($b.passes[$i];$gs[$r.id];$ss[$r.id])]})
