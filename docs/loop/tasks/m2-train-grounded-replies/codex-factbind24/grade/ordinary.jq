def indexed: INDEX(.key)|map_values(.value);
def need($ok;$msg): if $ok then . else error($msg) end;
($c|indexed) as $client|($s|indexed) as $stock|
($ii[0].rows|INDEX(.id)) as $raw|($b[0].rows|INDEX(.id)) as $blind|
($manifest[0]|INDEX(.id)) as $m|(.rows|INDEX(.id)) as $rr|
need(($client|keys)==($rr|keys) and ($stock|keys)==($rr|keys) and ($m|keys)==($rr|keys);"all attempts represented")|
[.rows[] as $w|$w.id as $id|$client[$id] as $x|$stock[$id] as $s|
 need(($x|del(.turns,.completed_turns))==($s|del(.turns,.completed_turns)) and
      all([$x,$s][];.completed_turns==([.turns[]|select(.stop=="eos" and .reply_ids[-1]==1)]|length)) and $x.protocol=="uor-r4.literal-role-dialogue/2" and $x.requested_turns==2 and
      ($x.turns|length)==(if $w.reached then 2 else 1 end) and
      $x.turns[0]==$s.turns[0] and $x.turns[0].user==$m[$id].turns[0] and
      $x.turns[0].prompt_ids==$w.first_prompt and $x.turns[0].reply_ids==$w.first_reply and
      $x.turns[0].stop==$w.first_stop and $w.reached==($w.first_stop=="eos");"ordinary history "+$id)|
 if $w.reached then
    $x.turns[1] as $t|$raw[$id] as $r|
    need($t.user==$m[$id].turns[1] and $t.prompt_ids==$blind[$id].prompt and $t.prompt_ids==$s.turns[1].prompt_ids and
         $t.fact_binding==($r|del(.id)) and $t.reply_ids==$r.reply and
         $t.stop==({"eos":"eos","exhausted":"reader_exhausted","cap":"max_tokens","abstained":"abstained"}[$r.terminal]);
         "ordinary/batch decision, replies or physical stop "+$id)|
    {id:$id,reached:true,terminal:$t.stop,reply_text:$t.reply_text}
 else {id:$id,reached:false,first_stop:$x.turns[0].stop} end]
