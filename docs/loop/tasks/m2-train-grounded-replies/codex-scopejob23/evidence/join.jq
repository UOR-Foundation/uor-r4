($refs[0]|INDEX(.id)) as $refs|map(INDEX(.id)) as $sets|
if ($sets|length)!=6 or ([$sets[]|keys]|unique|length)!=1 or ($sets[0]|keys)!=($refs|keys) then error("unequal arm/label census") else . end|
[$sets[0]|keys[] as $id|.[$id] as $row|$refs[$id] as $r|
 ($sets|map(.[$id].passes)) as [$b,$s,$j,$both,$t,$f]|
 $row|del(.passes,.mention_first,.mention_pair)+($r|{scope_wording,job_wording,factor_block,repeat_pair,scope_pair,job_pair,location,location_pair})+
 {arms:{baseline:$b,scope:$s,job:$j,both:$both,force_true:$t,force_false:$f,
 correct:(if $r.owed then $t else $f end),swapped:(if $r.owed then $f else $t end)}}]
