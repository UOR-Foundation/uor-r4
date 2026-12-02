def steps($row; $ids; $mode; $base):
  [range(0; $ids|length) as $i |
   (if ($row.completion=="home" and $i==$row.decision_offset and $ids[$i]==617) then
      (if $mode=="wrong_anchor" then ($row.first_prompt|length)
       else $base+($row.second_suffix|length)+$row.units[1].output_start end)
    else
      (first($row.units[] |
         ($i-.output_start-(.opener|length)) as $relative |
         select($relative>=0 and $relative<(.body|length)) |
         if $mode=="decoy" and .output_start==$row.units[2].output_start and $relative==0
         then $base+.rival_offset
         else $base+.source_start+$relative end) // 4294967295)
    end) as $address |
   {words:([range(0;21)|0]+[$address,$ids[$i]])}];

$reference[0] as $rows |
$rows[] as $row |
$row.completion=="home" as $go |
($row.first_prompt+[617,1]) as $history |
($history|length) as $base |
(if $go and $fixture=="early" then $row.expected[:$row.decision_offset]+[1]
 elif $go and $fixture=="absent" then $row.expected[:$row.home_decision_offset]+[1]
 elif $go and $fixture=="missing" then $row.expected[:-1]
 elif $go and $fixture=="spurious" then $row.expected+[1]
 elif ($go|not) and $fixture=="overwritten" then ($rows[]|select(.completion=="home").expected)
 else $row.expected end) as $ids |
(if $ids[-1]==1 then "eos" else "reader_exhausted" end) as $stop |
{id:$row.id,exit:0,record:{
 schema:"uor-r4.uor-chat-discrete-script/1",
 artifact_sha256:"2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302",
 tokenizer_sha256:"a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
 question_reader_sha256:"9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b",
 protocol:"uor-r4.literal-role-dialogue/2",
 requested_turns:2, completed_turns:(if $stop=="eos" then 2 else 1 end),
 turns:[
   {user:$row.turns[0],prompt_ids:$row.first_prompt,
    reply_ids:(if $fixture=="stale" then [620,1] else [617,1] end),stop:"eos",
    question_reader_trace:{first:[(if $fixture=="stale" then 620 else 617 end),1]|
       map({words:([range(0;21)|0]+[4294967295,.])})}},
   {user:$row.turns[1],prompt_ids:($history+$row.second_suffix),reply_ids:$ids,stop:$stop,
    question_reader_trace:{
      first:(if ($go|not) and $fixture=="overwritten"
             then steps($row;$row.expected;"good";$base)
             else steps($row;$ids;$fixture;$base) end),
      retry:(if ($go|not) and $fixture=="overwritten"
             then steps(($rows[]|select(.completion=="home"));$ids;"good";$base)
             else null end)}}]}}
