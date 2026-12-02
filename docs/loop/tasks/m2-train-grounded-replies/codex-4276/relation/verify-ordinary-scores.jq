def absent: 4294967295;
def fail_if($bad; $message): if $bad then error($message) else . end;
(INDEX($device[0][];.id)) as $scores |
fail_if(length!=512 or (map(.id)|unique|length)!=512 or ($scores|length)!=4096;
    "incorrect ordinary or device enrollment") |
[.[] | . as $row |
   fail_if($scores[$row.id]==null; "ordinary row outside literal device panel") |
   select(.reached) |
   $scores[$row.id].score as $score |
   $row.routing.clause as $route |
   fail_if($route==null or $route.attachment!=$attachment;
       "literal client did not execute the designated relation attachment") |
   fail_if($route.score!=(if $score.distances==[absent,absent] then null else $score end);
       "ordinary relation class distances, slots, vote or target differ from CUDA on " + $row.id) |
   {id:$row.id, distances:$score.distances, slots:$score.slots, selected:$score.selected}] as $cases |
{enrolled:length,reached_and_bit_identical:($cases|length),not_issued:(length-($cases|length)),rows:$cases}
