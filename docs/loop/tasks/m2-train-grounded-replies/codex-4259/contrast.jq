def change($a;$b):
  if $a.exact then (if $b.exact then "kept exact" else "lost exact" end)
  elif $b.exact then "became exact"
  elif $a.wrong.offset<$b.wrong.offset then "later"
  elif $a.wrong.offset>$b.wrong.offset then "earlier"
  elif $a.wrong.actual!=$b.wrong.actual or $a.wrong.expected!=$b.wrong.expected then "different token, same offset"
  else "same error" end;
($base|INDEX(.id)) as $baseline|
if (map(.id)|sort)!=($base|map(.id)|sort) then error("paired contrast missing a script") else
  [.[] as $r|["first","returned"][] as $p|
    {phase:$p,requested:$r.completion,order:$r.order,same_history:($r.earlier==$baseline[$r.id].earlier),
     result:change($baseline[$r.id][$p];$r[$p])}] |
  group_by(.)|map(.[0]+{n:length}) end
