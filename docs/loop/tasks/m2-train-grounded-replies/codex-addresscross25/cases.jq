def attempt($a; $i):
  {exact:$a.exact, stop:$a.stop, steps:$a.steps,
   wrong:($a.first_wrong | if .==null then null else
       {offset,expected,actual,expected_piece,actual_piece,reason,source:.selected.physical_address} end),
   first_ids:$a.ids[:4], home_release:($a.decision | if .==null then null else
      {offset,expected,actual,intact:.previous_prefix_exact,
       correct:.followed_intent,source:.read.physical_address} end),
   after_home:(if $i==null then [] else $a.ids[$i:$i+6] end),
   copies:[$a.units[] | {role,expected_addresses,opener_correct,entry,
       prefix_exact_through_opener,physical_through_period}]};
.[] | . as $r | {id,pair,order,completion,wording,fact,expected_text,expected_first_ids:.expected[:4],
  retry:.grade.retry,earlier:.grade.earlier_reply,reached:.grade.reached,
  first:attempt(.grade.first;$r.decision_offset),
  returned:attempt(.grade.returned;$r.decision_offset)}
