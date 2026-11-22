def hist:group_by(.)|map({v:.[0],n:length});
def compare_all($i):
  [.[]|.baseline[$i] as $b|.direct[$i] as $d|
   {was_exact:$b.exact,is_exact:$d.exact,ending,intent,
    entry_same:($b.entry==$d.entry and $b.is_source==$d.is_source and $b.reads[0]==$d.reads[0]),
    src_change:([range(0;([$b.reads,$d.reads]|map(length)|max)) as $j|
      select($b.reads[$j].source!=$d.reads[$j].source)|$j]|first),
    release_cursor_ok:(if $d.release==null or $d.next==null then null else
      ($d.release.index+1==$d.next.index and $d.release.source==$d.source_period and
       $d.next.incoming_cursor==$d.source_period and $d.next.lookup_cursor==$d.source_period) end),
    after_release:($d.next|if .==null then null else {action,emitted,source} end)}];
def stats: {rows:length,entry_same:(map(select(.entry_same))|length),
  earliest_address_change:(map(.src_change)|hist),release_cursor:(map(.release_cursor_ok)|hist),
  next_decisions:(map(.after_release)|hist)};
[("first","returned") as $stage|compare_all(if $stage=="first" then 0 else -1 end)|
 {stage:$stage,overall:stats,groups:(group_by([.ending,.intent,.was_exact,.is_exact])|
 map({ending:.[0].ending,intent:.[0].intent,baseline_exact:.[0].was_exact,direct_exact:.[0].is_exact,stats:stats}))}]
