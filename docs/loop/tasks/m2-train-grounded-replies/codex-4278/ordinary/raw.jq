# Raw integer trace checks from the protocol-2 frozen comparator.
# The bound carrier adds a separate observation without changing the raw words.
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

def feature:
  type=="array" and length==32 and
  all(.[];type=="number" and .==floor and .>=-256 and .<=256);
def route_match:
  .==null or ((.target|word) and (.distance|word) and (.votes|word) and .votes>0);
def check_routing($role):
  $role.routing as $r |
  if $r==null then . else
    (first($role.steps[] | select(.state.completed==1 and .before.completed==0)) // null) as $first_release |
    (first($role.steps[] | select(.candidate.action.kind==2 and .before.completed==0)) // null) as $first_copy |
    require((["legacy","whole","phased"]|index($r.mode))!=null and
      ($r.learned_admission|type)=="boolean" and ($r.admitted|type)=="boolean" and
      ($r.release_reached|type)=="boolean" and
      all($r.admission,$r.opening,$r.released; route_match) and
      (if $r.learned_admission then
         ($r.admission==null or $r.admission.target==0 or $r.admission.target==1) and
         $r.admitted==($r.admission.target==1)
       else $r.admission==null and $r.admitted end) and
      ($r.admitted or ($role.fallback and $role.steps==[] and $r.opening==null)) and
      ($role.instruction!=null or ($r.opening==null and $role.steps==[])) and
      ($r.window_entry==null or ($r.window_entry=="native" or $r.window_entry=="ordered" or $r.window_entry=="permuted")) and
      ($r.ending_locator==null or ($r.ending_locator=="unrestricted" or $r.ending_locator=="end" or $r.ending_locator=="start")) and
      all($r.admission_slot,$r.opening_slot; .==null or word) and
      ($r.mode!="legacy" or $r.window_entry!=null or ($r.opening==null and ($r.release_reached|not) and $r.released==null)) and
      ($r.verified_first_copy==(if $first_release!=null then $first_copy.candidate else null end)) and
      ($r.released==null or $r.release_reached) and
      (if $r.release_reached then
         ($r.opening!=null or $r.ending_locator!=null) and $r.verified_first_copy!=null and
         any($role.steps[]; .before.completed==2 and .state.completed==3)
       else true end);
      "routing claim disagrees with the ordinary admission, opening or authenticated release")
  end;
def check_bound($role):
  $role.bound_instruction as $b |
  if $b==null then . else
    require((["supplied","learned","hybrid"]|index($b.origin))!=null and
      (["take","defer","invalid_binding","ambiguous_binding","unresolved_fields","source_unavailable",
        "incompatible_writer","native_fallback"]|index($b.status))!=null and
      ($b.field_origins|length)==3 and all($b.field_origins[]; .=="supplied" or .=="learned") and
      ($b.release_reached|type)=="boolean" and
      ($b.status=="native_fallback" or $role.routing==null) and
      (if $b.status=="take" then
         ($b.initial_route==0 or $b.initial_route==2) and
         $b.original_first_copy!=null and $b.binding.polarity=="affirmed"
       elif $b.status=="native_fallback" then true
       else $role.fallback and ($role.steps==[]) and $b.initial_route==null and ($b.release_reached|not) end) and
      (if $b.status=="defer" then $b.binding.polarity=="excluded" else true end) and
      (if $b.release_reached then
         $b.verified_first_copy==$b.original_first_copy and $b.released_copy==$b.verified_first_copy and
         any($role.steps[];.before.completed==2 and .state.completed==3) and
         (if $b.release_status=="unresolved_action" then
            $b.pending==null and $b.released_route==null and $role.stop=="reader_exhausted" and
            ($role.steps[-1]|.before.completed==2 and .state.completed==3)
          else
            ($b.pending//$b.fields.pending) as $pending |
            ($pending=="continue" or $pending=="stop") and
            ($b.release_status==null or $b.release_status==$pending) and
            $b.released_route==($b.initial_route + if $pending=="continue" then 1 else 0 end)
          end)
       elif $b.release_status=="wrong_source" then
         $b.released_route==null and $role.stop=="reader_exhausted" and
         ($role.steps[-1]|.before.completed==2 and .state.completed==3)
       else $b.released_route==null end);
      "bound instruction contradicts route, fallback or verified-release trace")
  end;
def keyed_step($role; $before; $step):
  $role.routing as $r | $role.bound_instruction as $b |
  ($step.key.instruction|feature) and $step.key.completed==$before.completed and $step.key.recent==$before.recent and
  (if $b.status=="take" and $b.release_reached and $before.completed>=3 then
      $step.key.instruction==(first($role.steps[]|select(.before.completed==3))|.key.instruction)
   elif $b.status=="take" then
      $step.key.instruction==$role.steps[0].key.instruction
   elif $r.released!=null and $before.completed>=3 then
      $step.key.instruction==(first($role.steps[]|select(.before.completed==3))|.key.instruction)
   elif $r.opening!=null then
      $step.key.instruction==$role.steps[0].key.instruction
   else $step.key.instruction==$role.instruction end);

def sentence_end: .==1 or .==3 or .==16 or .==33;
def acquired_span($read; $role; $prompt):
  [range($role.user_start+2;$role.user_end) as $source |
   select($prompt[$source-2:$source]==$read.action and
          all($prompt[$source-2:$source+1][]; sentence_end|not)) |
   (first(range($source+1;$role.user_end) | select($prompt[.]|sentence_end)) // null) as $period |
   select($period!=null and $prompt[$period]==16) | [$source,$period]] ==
     [[$read.source,$read.period]];
def previous($read):
  if $read.next==null then null else [$read.source,$read.token] end;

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
      keyed_step($role;$before;$step) and
      ($step.before|has("previous")) and ($step.state|has("previous")) and
      $step.before.previous==previous($before) and $step.state.previous==previous($now) and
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
            acquired_span($now;$role;$prompt)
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
       ($role.instruction==null or ($role.instruction|feature)) and
       ($role.retries==0 or $role.retries==1); "invalid role-action trace envelope") |
    check_routing($role) | check_bound($role)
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
