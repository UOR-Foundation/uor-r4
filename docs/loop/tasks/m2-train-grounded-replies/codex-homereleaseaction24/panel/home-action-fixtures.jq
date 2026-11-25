def job:
 {role:"job",value:"test job",output_start:0,opener:[2997,1541,435],body:[91,92,16],
  source_start:3,source_period:5,decoy_offsets:[9],rival_offset:9,rival_next_id:73};
def home:
 {role:"home",value:"test home",output_start:6,opener:[617,2097,315],body:[91,73,16],
  source_start:9,source_period:11,decoy_offsets:[3],rival_offset:3,rival_next_id:92};
def units($completion):
 if $completion=="stop" then [job,home] else [job,home,(job|.output_start=12)] end;
def reference:
  {pair:"finite-home",cohort:"control",horizon:2,decision_offset:12,first_prompt:[0,98],
   second_suffix:[77,78,435,91,92,16,0,2997,315,91,73,16]} as $common |
  [("stop","continue") as $c | units($c) as $units |
    $common + {id:$c,completion:$c,turns:["A",$c],
      expected:([$units[]|.opener[],.body[]]+[1]),units:$units}];
def steps($ids; $wrong_opener):
  [4294967295,4294967295,6,7,8,9,4294967295,4294967295,12,13,14,15,
   16,17,18,7,8,9,4294967295] as $read |
  [range(0; $ids|length) as $i | {words:([range(0;21)|0] +
    [(if $ids[$i]==1 then 4294967295
      elif $wrong_opener and $i==12 then 11 else $read[$i] end),$ids[$i]])}];
def raw($control):
  reference as $refs |
  $refs[] as $r | $r.completion=="continue" as $go |
  (if $go and $control=="early" then $r.expected[:10]+[1]
   elif $go and $control=="missing" then $r.expected[:-1]
   elif $control=="opposite" then $refs[(if $go then 0 else 1 end)].expected
   elif ($go|not) and $control=="overwritten" then $refs[1].expected
   else $r.expected end) as $ids |
  {id:$r.id,exit:0,record:{
    schema:"uor-r4.uor-chat-discrete-script/1",
    artifact_sha256:"2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302",
    tokenizer_sha256:"a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
    question_reader_sha256:"9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b",
    protocol:"uor-r4.literal-role-dialogue/2",requested_turns:2,
    completed_turns:(if $ids[-1]==1 then 2 else 1 end),
    turns:[
      {user:$r.turns[0],prompt_ids:$r.first_prompt,reply_ids:[617,1],stop:"eos",
       question_reader_trace:{first:steps([617,1];false)}},
      {user:$r.turns[1],prompt_ids:($r.first_prompt+[617,1]+$r.second_suffix),
       reply_ids:$ids,stop:(if $ids[-1]==1 then "eos" else "reader_exhausted" end),
       question_reader_trace:{first:steps((if ($go|not) and $control=="overwritten"
          then $r.expected else $ids end);$go and $control=="wrong_opener"),
         retry:(if ($go|not) and $control=="overwritten" then steps($ids;false) else null end)}}]}};
if $fixture=="reference" then reference else raw($fixture) end
