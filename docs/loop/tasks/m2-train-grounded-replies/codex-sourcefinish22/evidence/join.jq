def arms:"baseline","source","defer","both","wrong","early";
map(INDEX(.id)) as $by|
if ([$by[]|keys]|unique|length)!=1 then error("arm census") else . end |
[$by[0]|keys[] as $id|.[$id]|del(.passes)+{arms:([range(0;6) as $i|{key:([arms][$i]),value:$by[$i][$id].passes}]|from_entries)}|
 .arms.baseline[0] as $b|if all(.arms[][0];.at==$b.at and .release==$b.release and .placements==$b.placements and
   (.at==null or .reply[:.at]==$b.reply[:$b.at])) then del(.arms[][].placements) else error("shared prefix/physical rows on "+.id) end]
