def check($actual;$expected;$class):
  if ($actual|keys)!=($expected|unique)
      or any($actual[]; .!= {bare:0, leading_space:0})
  then error("TRAIN scan coverage or token overlap: "+$class)
  else {class:$class, distinct_needles:($actual|length), overlap:0}
  end;
$manifest[0] as $rows |
[check($turns[0].turn_occurrences; [$rows[].turns[]];"both complete turns"),
 check($values[0].turn_occurrences; [$rows[]|.job_value,.home_value];"job and home values"),
 check($held[0].turn_occurrences; [$rows[]|select(.variant=="novel")|.repeat_instruction];"novel pending clauses")]
