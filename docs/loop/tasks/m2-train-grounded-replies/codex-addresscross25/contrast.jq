def movement($a; $b):
  if $a.exact then (if $b.exact then "kept_exact" else "lost_exact" end)
  elif $b.exact then "became_exact"
  elif $b.wrong.offset>$a.wrong.offset then "later"
  elif $b.wrong.offset<$a.wrong.offset then "earlier"
  elif [$a.wrong.expected,$a.wrong.actual] != [$b.wrong.expected,$b.wrong.actual] then "changed_at_same_offset"
  else "same_error" end;
($baseline|INDEX(.id)) as $original |
if (map(.id)|sort) != ($baseline|map(.id)|sort) then error("unmatched scripts") else
 [.[] as $row | $original[$row.id] as $peer | ["first","returned"][] as $p |
  {phase:$p,order:$row.order,completion:$row.completion,
   same_earlier_reply:($row.earlier==$peer.earlier),
   result:movement($peer[$p];$row[$p])}]
 | group_by([.phase,.order,.completion,.result,.same_earlier_reply])
 | map(.[0]+{n:length})
end
