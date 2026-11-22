[("baseline","direct") as $arm|(0,-1) as $p|
 {arm:$arm,pass:(if $p==0 then "first" else "returned" end),
  counts:([.[]|.[$arm][$p].unresolved|length]|group_by(.)|map({misses:.[0],rows:length})),
  events:([.[]|.[$arm][$p].unresolved[]|{form,action,entry,reason}]|group_by(.)|map(.[0]+{count:length}))}]
