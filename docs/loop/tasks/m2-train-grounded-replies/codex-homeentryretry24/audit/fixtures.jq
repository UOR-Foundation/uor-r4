def step($id; $loc): {words:([range(0;21)|0] + [($loc // 4294967295),$id])};
def step_ids: map(.words[22]);
def turn($user; $prompt; $first; $retry):
  (($retry // $first)|step_ids) as $ids |
  {user:$user,prompt_ids:$prompt,reply_ids:$ids,stop:(if $ids[-1] == 1 then "eos" else "reader_exhausted" end),
   question_reader_trace:{first:$first,retry:$retry}};

[0,11,12,13] as $previous_prompt |
[60,61,1] as $previous_ids |
([step(60;null),step(61;null),step(1;null)]) as $previous |
[21,30,31,16,22,30,32,16,19,13] as $suffix |
($previous_prompt + $previous_ids | length) as $base |
{role:"job",opener:[40,41,42],body:[30,31,16],output_start:0,source_start:1,source_period:3,rival_offset:5,rival_next_id:32,decoy_offsets:[5]} as $job |
{role:"home",opener:[50,51,52],body:[30,32,16],output_start:6,source_start:5,source_period:7,rival_offset:1,rival_next_id:31,decoy_offsets:[1]} as $home |
([$job.opener[]|step(.;null)] + [step(30;$base+1),step(31;$base+2),step(16;$base+3)]) as $job_steps |
([$home.opener[]|step(.;null)] + [step(30;$base+5),step(32;$base+6),step(16;$base+7)]) as $home_steps |
($job_steps + [step(1;null)]) as $stop |
($job_steps + $home_steps + [step(1;null)]) as $continue |
(["stop","continue"] | map(. as $completion |
 {id:$completion,pair:"frozen",completion:$completion,horizon:1,decision_offset:6,
  turns:["first",$completion],first_prompt:$previous_prompt,second_suffix:$suffix,
  units:(if $completion=="stop" then [$job] else [$job,$home] end),
  expected:(if $completion=="stop" then $stop else $continue end|step_ids)})) as $reference |
if $part == "reference" then $reference else
  $reference[] | . as $ref |
  (if $ref.completion == "stop" then $stop else $continue end) as $correct |
  (if $fault == "swapped" then (if $ref.completion == "stop" then $continue else $stop end)
   elif $fault == "extra_eos" and $ref.completion == "continue" then $correct + [step(1;null)]
   elif $fault == "no_eos" and $ref.completion == "continue" then $correct[:-1]
   elif $fault == "wrong_source" and $ref.completion == "continue" then $correct | .[9].words[21]=$base+1
   elif $fault == "wrong_source_after_failure" and $ref.completion == "continue"
     then $correct | .[6].words[22]=98 | .[9].words[21]=$base+1
   elif ($fault == "ladder_copy_won" or $fault == "ladder_equal_id_row_won") and $ref.completion == "continue"
     then $correct | .[9] = (step(30;null) | .words[0]=2 | .ladder = {
       copy:{source:($base+5),token:30},token:30,
       rows:[{row:{output:(if $fault=="ladder_copy_won" then 97 else 30 end),trust:[4,1]}}]})
   else $correct end) as $mutation |
  (if $ref.completion == "stop" and $fault == "retry_overwrites_stop" then $continue
   elif $ref.completion != "continue" or ($fault | startswith("retry") | not) or $fault == "retry_overwrites_stop" then null
   elif $fault == "retry_recover" then $correct
   elif $fault == "retry_wrong_source" then $correct | .[9].words[21]=$base+1
   elif $fault == "retry_first_extra_eos" then $correct
   else error("unregistered retry fixture") end) as $retry |
  (if $retry == null or $fault == "retry_overwrites_stop" then $mutation
   elif $fault == "retry_first_extra_eos" then $correct + [step(1;null)]
   else $mutation | .[6].words[22]=98 end) as $first |
  [turn("first";$previous_prompt;$previous;null),
   turn($ref.completion;($previous_prompt+$previous_ids+$suffix);$first;$retry)] |
  (if $fault == "false_history" and $ref.completion == "continue" then .[1].prompt_ids[4]=87 else . end) as $turns |
  {id:$ref.id,exit:0,record:{schema:"uor-r4.uor-chat-discrete-script/1",
    artifact_sha256:"2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302",
    tokenizer_sha256:"a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
    question_reader_sha256:"9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b",
    requested_turns:2,protocol:"uor-r4.literal-role-dialogue/2",
    completed_turns:([$turns[]|select(.stop=="eos")]|length),turns:$turns}}
end
