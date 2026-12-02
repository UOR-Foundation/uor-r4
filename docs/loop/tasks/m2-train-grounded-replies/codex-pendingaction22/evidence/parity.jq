def hist:group_by(.)|map({value:.[0],n:length});
def strip:map(del(.bit,.op));
. as $xs|($xs[0]|keys) as $ids|[("none","job","inferred") as $a|
 [ $ids[] as $id|$xs[0][$id].phases as $native|
   $xs[({"none":1,"job":2,"inferred":3}[$a])][$id].phases as $p |
   (if $a!="inferred" or $p[0].bit==null then 0 elif $p[0].bit then 2 else 1 end) as $idx|
   $xs[$idx][$id].phases as $control|
   {id:$id,has:($p[0].op!=null),bit:$p[0].bit,before_equal:(if $p[0].op!=null then $p[0].steps[:$p[0].op]==$native[0].steps[:$p[0].op] else null end),
    frozen_equal:(($p|strip)==($native|strip)),selected_equal:(($p|strip)==($control|strip))}]|
 {arm:$a,n:length,matched_first_prefix:map(select(.has)|.before_equal)|hist,inactive_full:map(select(.has|not)|.frozen_equal)|hist,
  inferred_control:(if $a=="inferred" then map([.bit,.selected_equal])|hist else null end)}]
