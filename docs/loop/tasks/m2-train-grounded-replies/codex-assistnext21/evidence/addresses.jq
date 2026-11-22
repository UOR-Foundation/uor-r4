map(.id as $id | .transcript|fromjson|.turns as $t |
  ($t[0].prompt_ids|length) as $s | $t[0].reply_ids as $r |
  if ($t|length)!=2 or ($r|length)==0 or $t[0].stop!="eos" or $r[-1]!=1 or
     $t[1].prompt_ids[:$s+($r|length)]!=($t[0].prompt_ids+$r)
  then error("first assistant turn did not reproduce the actual second-turn prefix")
  else {id:$id,start:$s,end:($s+($r|length)),opening:$r[:3]} end)
