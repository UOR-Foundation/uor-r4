def hist:group_by(.)|map({value:.[0],n:length});
def error_at($p):
 if $p.first_wrong==null then "exact" elif $p.value_index==null then "boundary_absent"
 elif $p.first_wrong.index<$p.value_index then "upstream" elif $p.first_wrong.index<$p.expected_period_index then "inside_value"
 elif $p.first_wrong.index==$p.expected_period_index then "source_period" else "after_source_period" end;
group_by([.ending,.intent])|map({ending:.[0].ending,intent:.[0].intent,counts:[
 ("advance","persistent") as $a|(0,-1) as $k|
 {arm:$a,pass:(if $k==0 then "first" else "returned" end),
  chains:([.[]|.[$a][$k]|[.source_period,(.span|map(.source)),.copy_armed,.physical_complete,.copy_release.index,
    .released_into.action,.released_into.emitted,.released_into.source]]|hist),
  retry_and_wrong:([.[]|.[$a][$k] as $p|[error_at($p),$p.first_wrong.expected,$p.first_wrong.actual,
   .[$a][0].first_unresolved.form,.[$a][0].first_unresolved.reason]]|hist)}]})
