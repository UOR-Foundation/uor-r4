include "raw";

def body_at($ref; $i):
  first($ref.units[] |
    ($i-.output_start-(.opener|length)) as $offset |
    select($offset>=0 and $offset<(.body|length)) | .+{index_in_body:$offset}) // null;

def role_steps($ref; $context; $base; $ids):
  reduce range(0;($ids|length)) as $i (
    {steps:[],state:{completed:0,recent:[absent,absent],cursor:absent,period:absent}};
    .state as $before | $ids[$i] as $token | body_at($ref;$i) as $unit |
    (if $unit==null then
      {action:(if $token==1 then {kind:3,a:0,b:0} else {kind:1,a:$token,b:0} end),
       token:$token,source:absent,period:absent}
    else
      ($base+$unit.source_start+$unit.index_in_body) as $source |
      {action:(if $unit.index_in_body==0 then
         {kind:2,a:$context[$source-2],b:$context[$source-1]}
        else {kind:4,a:0,b:0} end),
       token:$token,source:$source,period:($base+$unit.source_period)}
    end) as $c |
    .state = (if $c.action.kind==1 then $before | .recent=[$before.recent[1],$token]
      elif $c.action.kind==3 then $before
      elif $c.source==$c.period then
        {completed:($before.completed+1),recent:[absent,absent],cursor:absent,period:absent}
      else $before | .cursor=$c.source+1 | .period=$c.period end) |
    .state as $s |
    .steps += [{before:$before,state:$s,candidate:$c,
      key:{instruction:[range(0;32)|0],completed:$before.completed,recent:$before.recent},
      words:[$c.action.kind,$c.action.a,$c.action.b,$token,$c.source,$c.period,
        $s.completed,$s.recent[0],$s.recent[1],$s.cursor,$s.period]}]) | .steps;

def saved_steps($ref; $base; $ids; $change):
  [range(0;($ids|length)) as $i | body_at($ref;$i) as $unit |
   (if $ids[$i]==1 or $unit==null or $change=="no_source" then absent
    elif $change=="rival" and $unit.output_start==$ref.units[2].output_start and $unit.index_in_body==0
      then $base+$unit.rival_offset
    else $base+$unit.source_start+$unit.index_in_body end) as $source |
   {words:([range(0;21)|absent]+[$source,$ids[$i]])}];

$reference[0][] as $ref |
$greeting[0] as $anchor |
($anchor.turns[0].prompt_ids+$anchor.turns[0].reply_ids) as $history |
($history|length) as $base |
($history+$ref.second_suffix) as $context |
($ref.completion=="home") as $fourth |
(if $fixture=="early_eos" and $fourth then $ref.expected[:$ref.decision_offset]+[1]
 elif $fixture=="lost_stop" and ($fourth|not) then $reference[0][1].expected
 else $ref.expected end) as $ids |
(if $fixture=="lost_stop" and ($fourth|not) then $reference[0][1] else $ref end) as $returned |
$anchor | .requested_turns=2 | .completed_turns=2 |
.turns += [{user:$ref.turns[1],prompt_ids:$context,reply_ids:$ids,reply_text:$returned.expected_text,
   stop:"eos"}] |
if $fixture=="good" or $fixture=="false_claim" then
  .turns[1].role_action_trace={
    schema:"uor-r4.role-action-trace/1",user_start:($base+4),user_end:(($context|length)-6),
    instruction:[range(0;32)|0],steps:role_steps($ref;$context;$base;$ids),fallback:false,retries:0,stop:"eos"} |
  if $fixture=="false_claim" and $fourth then
    ($ref.units[2].output_start+3) as $at |
    .turns[1].role_action_trace.steps[$at].candidate.source=($base+$ref.units[2].rival_offset)
  else . end
else
  .turns[1].question_reader_trace={
    schema:"uor-r4.question-reader-trace/1",selection:"saved",
    first:(if $fixture=="lost_stop" and ($fourth|not) then saved_steps($ref;$base;$ref.expected;"exact")
           else saved_steps($ref;$base;$ids;$fixture) end),
    retry:(if $fixture=="lost_stop" and ($fourth|not) then saved_steps($returned;$base;$ids;"exact")
           else null end)} |
  if $fixture=="bogus_eos" and $fourth then .turns[1].question_reader_trace.first[-1].words[22]=9
  elif $fixture=="extra_eos" and $fourth then
    .turns[1].question_reader_trace.first += [.turns[1].question_reader_trace.first[-1]]
  elif $fixture=="stale_history" and $fourth then .turns[1].prompt_ids[($base-2)]=123
  else . end
end |
{id:$ref.id,exit:0,record:.}
