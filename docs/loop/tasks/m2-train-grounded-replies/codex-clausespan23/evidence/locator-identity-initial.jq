def table($rows):$rows | INDEX(.id);
table($pending) as $p | table($neutral) as $n |
. as $rows | [range(0;($rows[0]|length)) as $i |
  [$rows[]|.[$i]] as [$base,$right,$swap] | $base.id as $id |
  [$p[$id],$n[$id]] | map([range(.start;.end)]) as [$command,$distractor] |
  if $right.id!=$id or $swap.id!=$id or $right.location!=$base.location or $swap.location!=$base.location
    or $command==$distractor or ($command|length)==0 or ($distractor|length)==0 or ($command-$distractor)!=$command
  then error("span pairing "+$id) else . end |
  (if $base.location=="early" then $swap elif $base.location=="late" then $right else error("location") end) as $same |
  {id:$id,location:$base.location,receipts:($right.clause==$command and $swap.clause==$distractor and $base.clause==$same.clause),
    same_read_and_output:($base==$same)}] |
{rows:length,invalid:map(select((.receipts and .same_read_and_output)|not)),
 early:map(select(.location=="early"))|length,late:map(select(.location=="late"))|length}
