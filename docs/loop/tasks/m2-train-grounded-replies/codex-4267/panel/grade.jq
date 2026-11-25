include "raw";

def first_error($target; $actual; $from):
  first(range($from;([$target,$actual]|map(length)|max)) as $i |
    select($target[$i]!=$actual[$i]) |
    {offset:$i,expected:$target[$i],actual:$actual[$i],
     reason:(if $actual[$i]==null then "missing" elif $target[$i]==null then "extra"
       elif $actual[$i]==1 then "early_eos" else "token" end)}) // null;

def opening_role($ids):
  if $ids[:3]==[2997,1541,435] then "job"
  elif $ids[:3]==[617,2097,315] then "home"
  else null end;
def selected_admission($trace; $later):
  $trace.routing as $r |
  if $later==null then "unreached"
  elif $trace==null then "signed_reader_only"
  elif $r.learned_admission and $r.admission.target==0 then "policy_defer"
  elif $r.learned_admission and $r.admission==null then "policy_no_match"
  elif ($trace.instruction==null) then "no_eligible_declarations"
  elif $trace.fallback then "admitted_no_action"
  else "emitted" end;

def sourced_unit($unit; $lane; $prompt; $base):
  ($base+$unit.source_start) as $start | ($base+$unit.source_period) as $period |
  ($unit.output_start+($unit.opener|length)) as $at |
  ($unit.body|length) as $size |
  require($start>=$base+4 and $period<($prompt|length)-6 and $prompt[$start:$period+1]==$unit.body;
    "declared reference span does not exist at the expected physical user-tape location") |
  [range(0;$size) as $i |
   $lane.read[$at+$i] as $step |
   {offset:($at+$i),expected_source:($start+$i),expected_token:$unit.body[$i],read:$step,
    physical:($step.source==$start+$i and $step.token==$unit.body[$i]),
    cursor:(if $step.kind!=null then
      $step.period==$period and
      (if $i==0 then $step.kind==2 and $step.next==$start+1
       elif $i==$size-1 then $step.kind==4 and $step.next==null and $step.active_period==null
       else $step.kind==4 and $step.next==$start+$i+1 end)
      elif $step.cursor==null then false
      else $step.cursor.source==$start+$i and
        (if $i==0 then $step.cursor.transition=="acquired" and $step.cursor.period==$period
         elif $i==$size-1 then $step.cursor.transition=="released" and $step.prior_source==$start+$i-1
         else $step.cursor.transition=="advanced" and $step.cursor.period==$period and $step.prior_source==$start+$i-1 end)
      end)}
  ] as $reads |
  {role:$unit.role,output_at:$unit.output_start,source:$start,period:$period,
   value_at:$at,source_entries:$reads,
   opening_ids:$lane.ids[$unit.output_start:$at],opening_reads:$lane.read[$unit.output_start:$at],
   opening_exact:($lane.ids[$unit.output_start:$at]==$unit.opener),
   body_text_exact:($lane.ids[$at:$at+$size]==$unit.body),
   sourced_through_period:all($reads[];.physical),
   cursor_through_period:all($reads[];.physical and .cursor),
   same_id_rival:($unit.rival_offset!=null and $reads[0].read.source==$base+$unit.rival_offset and
                 $reads[0].read.token==$unit.body[0] and $prompt[$base+$unit.rival_offset+1]!=$unit.body[1])};

def score($ref; $lane; $prompt; $base):
  if $lane==null then null else
    $ref.expected as $target |
    (($target|length)>0) as $has_target |
    $ref.decision_offset as $decision |
    (if $ref.units==null then [] else [$ref.units[] | sourced_unit(.;$lane;$prompt;$base)] end) as $units |
    (if $has_target then $lane.stop=="eos" and $lane.ids==$target else null end) as $exact |
    {ids:$lane.ids,stop:$lane.stop,steps:$lane.steps,exact:$exact,
     first_error:(if $has_target then first_error($target;$lane.ids;0) else null end),
     actual_first_role:opening_role($lane.ids),
     actual_copy_reads:([$lane.read[] | select(.source!=null)]|length),
     actual_cursor_releases:([$lane.read[] |
       select((.kind==4 and .next==null) or .cursor.transition=="released")]|length),
     all_sourced:(($units|length)>0 and all($units[];.opening_exact and .sourced_through_period)),
     all_cursors:(($units|length)>0 and all($units[];.opening_exact and .cursor_through_period)),
     exact_authenticated:($exact and ($units|length)>0 and
       all($units[];.opening_exact and .cursor_through_period)),
     units:$units,first_role_correct:$units[0].opening_exact,
     final_read:$lane.read[-1],
     decision:(if $decision==null then null else
       {at:$decision,near:$lane.read[([$decision-1,0]|max):$decision+3],
        eligible:($lane.ids[:$decision]==$target[:$decision]),
        third_unit_source:($units[2].sourced_through_period==true),
        third_unit_cursor:($units[2].cursor_through_period==true),
        physical_period:(($units|length)>=3 and all($units[:3][];.opening_exact and .sourced_through_period)),
        verified_period:(($units|length)>=3 and $lane.ids[:$decision]==$target[:$decision] and
          all($units[:3][];.opening_exact and .cursor_through_period)),
        chose:(if $lane.ids[$decision]==null then "no_read" elif $lane.ids[$decision]==1 then "stop"
               else opening_role($lane.ids[$decision:]) // "other" end),
        first_error_after:first_error($target;$lane.ids;$decision)}
     end)}
  end;

def case_grade($ref; $group; $artifact; $codec):
  .record as $run | $run.turns as $turns | $turns[0] as $first | $turns[1] as $second |
  require(.exit==0 and $run.schema=="uor-r4.uor-chat-discrete-script/1" and
    $run.protocol=="uor-r4.literal-role-dialogue/2" and $run.requested_turns==2 and
    $run.artifact_sha256==$artifact and $run.tokenizer_sha256==$codec and
    ($run.question_reader_sha256|test("^[0-9a-f]{64}$")) and
    ($turns|length)>=1 and ($turns|length)<=2 and
    [$turns[].user]==$ref.turns[:($turns|length)] and
    ($ref.first_prompt==null or $first.prompt_ids==$ref.first_prompt) and
    ($ref.expected==[] or ($ref.expected[-1]==1 and ($ref.expected[:-1]|index(1))==null));
    "invalid ordinary transcript identity or source user scripts") |
  [ $turns[] | require((.prompt_ids|type)=="array" and all(.prompt_ids[];word) and
       (.reply_text|type)=="string"; "invalid prompt IDs or visible reply") | lanes(.) ] as $attempts |
  require($run.completed_turns==([$attempts[]|select(.returned.stop=="eos")]|length) and
    (if $attempts[0].returned.stop=="eos" then $second!=null else $second==null end);
      "turn progress did not follow actual first reply EOS") |
  ($first.prompt_ids+$first.reply_ids) as $history | ($history|length) as $base |
  require($second==null or ($second.prompt_ids[:$base]==$history and
    ($ref.second_suffix==null or $second.prompt_ids[$base:]==$ref.second_suffix) and
    ($ref.second_suffix==null or $second.role_action_trace==null or
    [$second.role_action_trace.user_start,$second.role_action_trace.user_end]==
      [$base+4,($second.prompt_ids|length)-6]));
      "actual second turn did not use its generated assistant history and frozen user prompt") |
  (if $second==null or $ref.expected_text==null then null else $second.reply_text==$ref.expected_text end) as $visible |
  $attempts[1] as $later |
  $second.role_action_trace as $trace |
  (if $second==null then null else score($ref;$later.returned;$second.prompt_ids;$base) end) as $returned |
  require($visible==null or ($returned.exact|not) or $visible;
    "correct raw token IDs and EOS disagree with the visible transcript") |
  {id:$ref.id,cohort:$group,pair:$ref.pair,role_pair:$ref.role_pair,admission_pair:$ref.admission_pair,
   order:$ref.order,wording:$ref.wording,family:$ref.family,fact:$ref.fact,horizon:$ref.horizon,
   kind:$ref.kind,expected_admission:$ref.admission,expected_first_role:$ref.first,
   expected_remaining:$ref.remaining,limited_role:$ref.limited_role,
   requested_order:$ref.requested_order,completion:($ref.completion//"stop"),target:$ref.expected,
   earlier:{mode:$attempts[0].mode,ids:$first.reply_ids,stop:$first.stop,text:$first.reply_text,prompt:$first.prompt_ids,
     first_steps:$attempts[0].first.steps,retry_steps:($attempts[0].retry.steps//0)},
   reached:($second!=null),later_mode:$later.mode,
   prompt:$second.prompt_ids,
   admission:{event:selected_admission($trace;$later),took_over:($later.mode=="learned"),
     no_eligible_declarations:($trace!=null and $trace.instruction==null),
     matched_target:$trace.routing.admission.target,learned:$trace.routing.learned_admission,
     admitted:$trace.routing.admitted,grounded_tokens:($trace.steps|length),
     pre_output_deferral:($trace.routing.learned_admission==true and
       $trace.routing.admitted==false and $trace.fallback and $trace.steps==[]),
     explicit_zero_token_defer:($trace.routing.learned_admission==true and
       $trace.routing.admission.target==0 and $trace.fallback and $trace.steps==[])},
   routing:$trace.routing,
   unreached_error:(if $second==null and ($ref.expected|length)>0 then
     {offset:0,expected:$ref.expected[0],actual:null,reason:"unreached"} else null end),
   retry:($later.retry!=null),visible_exact:$visible,visible_text:$second.reply_text,
   first:(if $second==null then null else score($ref;$later.first;$second.prompt_ids;$base) end),
   returned:$returned};

INDEX($reference[0][];.id) as $references |
require(($raw|length)==($references|length) and ($raw|map(.id)|unique|length)==($references|length);
  "missing, duplicate, or extra raw case IDs") |
[$raw[] | .id as $id | try (
  require($references[$id]!=null; "unregistered raw ID") |
  case_grade($references[$id];$group;$artifact;$codec)
) catch error($group+"/"+$id+": "+.)]
