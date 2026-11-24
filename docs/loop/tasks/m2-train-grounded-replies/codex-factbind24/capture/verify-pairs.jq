def need($ok;$msg): if $ok then . else error($msg) end;
($b[0].rows|INDEX(.id)) as $bp | ($roles[0].rows|INDEX(.id)) as $rp | ($s[0].rows|INDEX(.id)) as $sp |
.rows | need(length==128 and (map(.id)|unique|length)==128;"invalid full denominator") |
need((map(select(.reached)|.id)|sort)==($bp|keys) and ($bp|keys)==($rp|keys) and ($bp|keys)==($sp|keys);"blind/oracle mismatch") |
need(group_by(.pair)|length==64 and all(.[];(map(.role)|sort)==["home","job"] and (map(.first_prompt)|unique|length)==1 and
 (map(.first_reply)|unique|length)==1 and (map(.reached)|unique|length)==1 and (map(.alternatives)|unique|length)==1);
 "unequal paired history") |
need(all(.[]|select(.reached);. as $r|($bp[.id]|keys)==["id","prompt"] and $rp[.id].role==.role and
 all(["job","home"][];. as $k|$r.sources[$k] as $src|$sp[$r.id][$k] as $bound|
   if $src==null then $bound==null and $r.alternatives[$k]==null else
    $bound==[$src.start,$src.period] and $bp[$r.id].prompt[$bound[0]:($bound[1]+1)]==$r.alternatives[$k][3:-1] and
    $r.alternatives[$k][-1]==1 end));"physical interval mismatch")
| true
