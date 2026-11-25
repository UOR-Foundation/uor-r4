include "raw";

def body_at($ref; $i):
  first($ref.units[] |
    ($i-.output_start-(.opener|length)) as $offset |
    select($offset>=0 and $offset<(.body|length)) | .+{index_in_body:$offset}) // null;

def role_steps($ref; $context; $base; $ids):
  reduce range(0;($ids|length)) as $i (
    {steps:[],state:{completed:0,recent:[absent,absent],cursor:absent,period:absent,previous:null}};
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
        {completed:($before.completed+1),recent:[absent,absent],cursor:absent,period:absent,previous:null}
      else $before | .cursor=$c.source+1 | .period=$c.period | .previous=[$c.source,$c.token] end) |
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
(if $fixture=="wrong_role" then
   ($opposite[0][] | select(.role_pair==$ref.role_pair and .id!=$ref.id))
 elif $fixture=="lost_stop" and ($fourth|not) then $reference[0][1] else $ref end) as $returned |
(if $fixture=="early_eos" and $fourth then $ref.expected[:$ref.decision_offset]+[1]
 elif $fixture=="lost_stop" and ($fourth|not) then $reference[0][1].expected
 else $returned.expected end) as $ids |
$anchor | .requested_turns=2 | .completed_turns=2 |
.turns += [{user:$ref.turns[1],prompt_ids:$context,reply_ids:$ids,reply_text:$returned.expected_text,
   stop:"eos"}] |
if (["good","false_claim","wrong_role","routed","forged_previous","early_switch","missing_first_copy"]|index($fixture))!=null then
  .turns[1].role_action_trace={
    schema:"uor-r4.role-action-trace/1",user_start:($base+4),user_end:(($context|length)-6),
    instruction:[range(0;32)|0],steps:role_steps($returned;$context;$base;$ids),fallback:false,retries:0,stop:"eos"} |
  if $fixture=="false_claim" and $fourth then
    ($ref.units[2].output_start+3) as $at |
    .turns[1].role_action_trace.steps[$at].candidate.source=($base+$ref.units[2].rival_offset)
  elif $fixture=="forged_previous" then
    .turns[1].role_action_trace.steps[] |=
      (.before.previous=[4294967294,4294967294] | .state.previous=[4294967294,4294967294])
  elif (["routed","early_switch","missing_first_copy"]|index($fixture))!=null then
    .turns[1].role_action_trace |= ( . as $trace |
      .routing={mode:"phased",learned_admission:true,admission:{target:1,distance:1,votes:1},
        admitted:true,opening:{target:0,distance:2,votes:2},release_reached:true,
        released:{target:1,distance:3,votes:3},
        verified_first_copy:(first($trace.steps[] | select(.candidate.action.kind==2)).candidate)} |
      .steps[] |= ( .key.instruction=[range(0;32) | if .==0 then 1 else 0 end] |
        if .before.completed>=3 then .key.instruction[0]=2 else . end) |
      if $fixture=="early_switch" then .steps[1].key.instruction[0]=2
      elif $fixture=="missing_first_copy" then .routing.verified_first_copy=null else . end )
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
  elif $fixture=="policy_defer" or $fixture=="policy_no_match" then
    .turns[1].role_action_trace={schema:"uor-r4.role-action-trace/1",
      user_start:($base+4),user_end:(($context|length)-6),
      instruction:[range(0;32)|0],steps:[],fallback:true,retries:0,stop:"eos",
      routing:{mode:"legacy",learned_admission:true,admitted:false,
        admission:(if $fixture=="policy_defer" then {target:0,distance:2,votes:2} else null end),
        opening:null,release_reached:false,released:null,verified_first_copy:null}}
  elif $fixture=="unreached" then
    .completed_turns=0 | .turns=[.turns[0] |
      .reply_ids=.reply_ids[:-1] | .question_reader_trace.first=.question_reader_trace.first[:-1] |
      .stop="reader_exhausted" ]
  else . end
end |
{id:$ref.id,exit:0,record:.}
