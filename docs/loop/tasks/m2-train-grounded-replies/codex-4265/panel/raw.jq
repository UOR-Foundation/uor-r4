def require($ok; $message): if $ok then . else error($message) end;
def absent: 4294967295;
def address: if .==absent then null else . end;
def word: type=="number" and .==floor and .>=0 and .<=absent;
def stop($ids):
  if $ids[-1]==1 then "eos"
  elif ($ids|length)==48 then "max_tokens"
  else "reader_exhausted" end;
def source_on($read; $tape): $read.source!=null and
  0<=$read.source and $read.source<($tape|length) and $read.token==$tape[$read.source];

def saved_read:
  {token:.words[22],source:(.words[21]|address),entry:.words[16],
   prior_source:(.words[14]|address),cursor:.ordinary_cursor,
   lower_proposal:.ladder.copy.source,kind:null};

def role_read:
  . as $step | .words as $w |
  require($w==[$step.candidate.action.kind,$step.candidate.action.a,$step.candidate.action.b,
    $step.candidate.token,$step.candidate.source,$step.candidate.period,$step.state.completed,
    $step.state.recent[0],$step.state.recent[1],$step.state.cursor,$step.state.period];
    "structured learned read disagrees with raw words") |
  {token:$w[3],source:($w[4]|address),period:($w[5]|address),kind:$w[0],
   completed:$w[6],recent:$w[7:9],next:($w[9]|address),active_period:($w[10]|address),
   action:$w[1:3]};

def attempt($steps; $width; $prompt; $role):
  require(($steps|type)=="array" and ($steps|length)<=48 and
    all($steps[]; (.words|type)=="array" and (.words|length)==$width and all(.words[];word));
    "invalid integer trace shape") |
  [$steps[] | if $width==11 then role_read else saved_read end] as $reads |
  [$reads[].token] as $ids |
  require(($ids[:-1]|index(1))==null; "EOS is followed by another token") |
  require(all(range(0;($reads|length)); . as $i | $reads[$i] as $read |
    $read.source==null or source_on($read; ($prompt+$ids[:$i])));
    "attached source is missing from the actual tape") |
  if $width==11 then
    require(all(range(0;($reads|length)); . as $i | $reads[$i] as $now |
      (if $i==0 then {completed:0,recent:[absent,absent],next:null,active_period:null}
       else $reads[$i-1] end) as $before |
      $steps[$i] as $step |
      $step.key=={instruction:$role.instruction,completed:$before.completed,recent:$before.recent} and
      [$step.before.completed,$step.before.recent,($step.before.cursor|address),($step.before.period|address)]==
        [$before.completed,$before.recent,$before.next,$before.active_period] and
      (if $now.kind==1 then
         $before.next==null and $now.next==null and $now.active_period==null and
         $now.token!=1 and $now.action==[$now.token,0] and $now.source==null and $now.period==null and
         $now.completed==$before.completed and $now.recent==[$before.recent[1],$now.token]
       elif $now.kind==3 then
         $before.next==null and $now.next==null and $now.active_period==null and
         $now.token==1 and $now.action==[0,0] and $now.source==null and $now.period==null and
         $now.completed==$before.completed and $now.recent==$before.recent
       elif ($now.kind==2 or $now.kind==4) then
         $now.source!=null and $now.period!=null and
         $role.user_start<=$now.source and $now.source<=$now.period and $now.period<$role.user_end and
         $prompt[$now.period]==16 and
         (if $now.kind==2 then
            $before.next==null and $role.user_start+2<=$now.source and $now.source<$now.period and
            $now.action==$prompt[$now.source-2:$now.source]
          else $now.action==[0,0] and $now.source==$before.next and $now.period==$before.active_period end) and
         (if $now.source==$now.period then
            $now.next==null and $now.active_period==null and
            $now.completed==$before.completed+1 and $now.recent==[absent,absent]
          else $now.next==$now.source+1 and $now.active_period==$now.period and
            $now.completed==$before.completed and $now.recent==$before.recent end)
       else false end)); "learned read contradicts the raw cursor transition or current-user tape")
  else . end |
  {ids:$ids,read:$reads,stop:stop($ids),steps:($reads|length)};

def lanes($turn):
  $turn.question_reader_trace as $saved | $turn.role_action_trace as $role |
  (if $role==null then . else
    require($role.schema=="uor-r4.role-action-trace/1" and
       ($role.fallback|type)=="boolean" and $role.stop==$turn.stop and
       ($role.user_start|word) and ($role.user_end|word) and $role.user_start<=$role.user_end and
       $role.user_end<=($turn.prompt_ids|length) and
       ($role.instruction==null or (($role.instruction|length)==32 and
          all($role.instruction[];type=="number" and .==floor and .>=-256 and .<=256))) and
       ($role.retries==0 or $role.retries==1); "invalid role-action trace envelope")
  end) |
  (if $role!=null and $role.fallback==false then
     require($saved==null and $role.retries==0 and $role.instruction!=null;
       "learned trace incorrectly has a fallback retry") |
     {mode:"learned",first:attempt($role.steps;11;$turn.prompt_ids;$role),retry:null}
   else
     require($saved.schema=="uor-r4.question-reader-trace/1" and $saved.selection=="saved" and
       ($role==null or ($role.steps==[] and
         $role.retries==(if $saved.retry==null then 0 else 1 end)));
        "ordinary capture omitted saved trace or carried a supplied question-reader policy") |
     {mode:(if $role==null then "saved" else "fallback" end),
      first:attempt($saved.first;23;$turn.prompt_ids;null),
      retry:(if $saved.retry==null then null else attempt($saved.retry;23;$turn.prompt_ids;null) end)}
   end) |
  .returned=(.retry//.first) |
  require(.returned.ids==$turn.reply_ids and .returned.stop==$turn.stop;
    "claimed reply IDs or EOS do not match the returned raw steps");
