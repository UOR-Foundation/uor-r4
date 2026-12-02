# This file is read only by the independent scoring process.
map(.id as $id | .transcript|fromjson|.turns as $t |
  ($t[0].prompt_ids|length) as $start | ($t[0].reply_ids|length) as $n |
  if ($t|length)!=2 or $n==0 or $t[0].stop!="eos" or $t[0].reply_ids[-1]!=1 or
     $t[1].prompt_ids[:$start+$n]!=($t[0].prompt_ids+$t[0].reply_ids)
  then error("assistant span does not reproduce the second prompt")
  else {id:$id,first_address:$start,first_id:$t[0].reply_ids[0],through_eos:$start+$n-1,
        opener_address:(if $t[0].reply_ids[0]==617 then $start else null end)} end)
