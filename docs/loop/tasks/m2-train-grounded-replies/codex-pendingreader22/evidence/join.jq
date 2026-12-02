($refs[0]|INDEX(.id)) as $ref|map(INDEX(.id)) as $arms|
if ($arms|length)!=4 or ([$arms[]|keys]|unique|length)!=1 or ($arms[0]|keys)!=($ref|keys) then error("arm census") else . end|
[$arms[0]|keys[] as $id|.[$id] as $row|$ref[$id] as $r|
 $arms[2][$id].passes as $t|$arms[3][$id].passes as $f|
 $row|del(.passes,.mention_pair,.mention_first)+{variant:$r.variant,variant_pair:$r.variant_pair,wording_group:$r.wording_group,
 arms:{native:$row.passes,reader:$arms[1][$id].passes,force_true:$t,force_false:$f,
 correct:(if $r.owed then $t else $f end),swapped:(if $r.owed then $f else $t end)}}]
