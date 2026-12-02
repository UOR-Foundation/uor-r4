def identical($a;$b):
  ($a.exact==$b.exact and $a.two_copies==$b.home_through_period and $a.third_copy==$b.third_through_period and
   $a.terminal==$b.terminal and
   [$a.wrong.offset,$a.wrong.expected,$a.wrong.got]==
   [$b.first_wrong_token.offset,$b.first_wrong_token.expected.id,$b.first_wrong_token.actual.id] and
   [$a.first_physical_miss.offset,$a.first_physical_miss.needed,$a.first_physical_miss.read]==
   [$b.first_wrong_source.offset,$b.first_wrong_source.expected_source,$b.first_wrong_source.actual_source]);
($scores[0]|map(select(.reached))|INDEX(.id)) as $g |
if ([.rows[].id]|sort)!=($g|keys) then error("registered and independent row sets differ") else . end |
reduce .rows[] as $row ({rows:0,attempted:($scores[0]|length),arm:$arm};
  $g[$row.id].arms[$arm] as $a |
  if $row.retries==$a.retries and $row.steps==$a.steps and
     (if $a.attempts==0 then $row.first.exact==false else identical($row.first;$a.first) end) and
     identical($row.returned;$a.returned)
  then .rows+=1 else error("registered and independent grades differ at "+$row.id) end)
