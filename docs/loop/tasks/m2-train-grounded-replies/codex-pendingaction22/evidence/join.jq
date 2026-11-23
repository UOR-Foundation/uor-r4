map(INDEX(.id)) as $by|if ([$by[]|keys]|unique|length)!=1 or ($by|length)!=4 then error("arm census") else . end|
[$by[0]|keys[] as $k|.[$k] as $r|$by[1][$k].passes as $none|$by[2][$k].passes as $job|
 $r|del(.passes)+{arms:{baseline:$r.passes,none:$none,job:$job,inferred:$by[3][$k].passes,
 correct:(if $r.owed then $job else $none end),swapped:(if $r.owed then $none else $job end)}}]
