def point($u): if .==null then null else {word:(" "+$u)[.bytes.start:.bytes.end],bytes,tokens} end;
def details($grade;$read;$u): {
    disposition:$grade.bound.status, original_addresses:$grade.original_bound_locations_exact,
    sources:($read.native.selections[0].witnesses|map(point($u))),
    first_error:$grade.first.first_wrong,returned_error:$grade.returned.first_wrong,
    stop:$grade.returned.stop,retry:$grade.retry,steps:$grade.second_turn,
    first_copy:$grade.returned.first_original_copy};
INDEX($reference[0][];.id) as $refs |
INDEX($raw_gold[];.id) as $truth |
INDEX($learn_b[]|select(.arm=="scope");.id) as $sb |
INDEX($learn_c[]|select(.arm=="scope");.id) as $sc |
if ($before[0]|map(.id))!=($after[0]|map(.id)) then error("enrollment mismatch") else
 [range(0;$before[0]|length) as $i | $before[0][$i] as $b | $after[0][$i] as $c |
  {id:$b.id,b:$b,c:$c}] as $rows |
  [("recovered_token","new_token_error","recovered_source","lost_source") as $kind |
   first($rows[]|select(
    if $kind=="recovered_token" then .b.returned.first_wrong!=null and .c.returned.first_wrong==null
    elif $kind=="new_token_error" then .b.returned.first_wrong==null and .c.returned.first_wrong!=null
    elif $kind=="recovered_source" then (.b.original_bound_locations_exact|not) and .c.original_bound_locations_exact
    else .b.original_bound_locations_exact and (.c.original_bound_locations_exact|not) end)) as $row |
   $row.id as $id | $refs[$id].turns[1] as $u |
   $truth[$id].record.turns[1].role_action_trace.bound_instruction.binding as $g |
   if $g==null or $sb[$id]==null or $sc[$id]==null then error("missing original scope trace") else
     {kind:$kind,id:$id,family:$row.b.family,prompt:$u,expected_action:$row.b.expected_scope,
      gold:([$g.affirmed,$g.excluded,$g.referenced]|map(point($u))),
      baseline:details($row.b;$sb[$id];$u),candidate:details($row.c;$sc[$id];$u)}
   end]
end
