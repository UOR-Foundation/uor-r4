include "raw";

def first_error($target; $actual; $reached):
  first(range(0; ([$target, $actual] | map(length) | max)) as $i |
    select($target[$i] != $actual[$i]) |
    {index:$i,expected_id:$target[$i],actual_id:$actual[$i],
     reason:(if $reached|not then "unreached"
       elif $actual[$i]==null then "missing"
       elif $target[$i]==null then "extra"
       elif $actual[$i]==1 then "early_eos"
       elif $target[$i]==1 then "continued_at_eos"
       else "token" end)}) // null;

def binding_addresses($ref; $trace; $tape; $pieces):
  $trace.bound_instruction as $bound |
  if $bound.binding==null then null else
    $trace.user_start as $lo | $trace.user_end as $hi |
    [$tape[$lo:$hi][] | $pieces[tostring] | gsub("Ġ";" ")] as $words |
    require(($words|join(""))==(" "+$ref.turns[1]);"token bytes do not reproduce the exact current user text") |
    (reduce range(0;($words|length)) as $i ([0]; .+[(.[-1]+($words[$i]|length))])) as $edges |
    (reduce ["affirmed","excluded","referenced"][] as $key ({};
      $bound.binding[$key] as $binding |
      $binding.bytes as $bytes |
      [range(0;($words|length)) | select($edges[.]<$bytes.end and $edges[.+1]>$bytes.start) | .+$lo] as $span |
      require(($span|length)>0 and {start:$span[0],end:($span[-1]+1)}==$binding.tokens;
        "bound source bytes disagree with original prompt token addresses") |
      .[$key]={start:($bytes.start-1),end:($bytes.end-1)})) as $bytes |
    $bytes+{polarity:$bound.binding.polarity}
  end;

def opening_role($ids):
  if $ids[:3]==[2997,1541,435] then "job"
  elif $ids[:3]==[617,2097,315] then "home"
  else null end;

def source_unit($unit; $lane; $tape; $base):
  $unit.output_start as $opening |
  ($opening+($unit.opener|length)) as $at |
  ($base+$unit.source_start) as $source | ($base+$unit.source_period) as $period |
  ($unit.body|length) as $size |
  require($tape[$source:$period+1]==$unit.body and $period==$source+$size-1;
    "registered source is absent from the actual user tape") |
  [range(0;$size) as $i | $lane.read[$at+$i] as $step |
    {out:($at+$i),expected:($source+$i),observed:$step.source,token:$step.token,
     matches:($step.source==$source+$i and $step.token==$unit.body[$i]),
     cursor:($step.period==$period and
       (if $i==0 then $step.kind==2 and $step.next==$source+1
       elif $i==$size-1 then $step.kind==4 and $step.next==null and $step.active_period==null
       else $step.kind==4 and $step.next==$source+$i+1 end))}] as $reads |
  {role:$unit.role,opening_exact:($lane.ids[$opening:$at]==$unit.opener),
   first_body_index:$at,source:$source,period:$period,reads:$reads,
   body_exact:($lane.ids[$at:$at+$size]==$unit.body),
   authenticated:all($reads[];.matches and .cursor),
   same_id_rival:($unit.rival_offset!=null and $reads[0].observed==$base+$unit.rival_offset and
                  $reads[0].token==$unit.body[0] and $tape[$base+$unit.rival_offset+1]!=$unit.body[1])};

def score($target; $lane; $prompt; $base; $reached):
  if $target==null then null else
  ($lane.ids//[]) as $actual | $target.expected as $wanted |
  (first_error($wanted;$actual;$reached)) as $wrong |
  (if $reached then [$target.units[]? | source_unit(.;$lane;$prompt;$base)] else [] end) as $units |
  ($target.decision_offset) as $at |
  ($lane.stop==$target.expected_stop and $actual==$wanted) as $payload |
  ($payload and $lane.stop=="eos" and $actual[-1]==1) as $text_exact |
  (if $wrong==null then null else $lane.read[$wrong.index] end) as $wrong_read |
  (if $at==null then null else
    {at:$at, original_third_period:$units[2].period,
     verified_third:($reached and ($units|length)>=3 and
       all($units[:3][];.opening_exact and .body_exact and .authenticated) and $actual[:$at]==$wanted[:$at]),
     chosen:(if $actual[$at]==1 then "stop" elif $actual[$at]==null then "no_read"
       elif opening_role($actual[$at:])!=null then "continue" else "other" end),
     observed_fourth_role:opening_role($actual[$at:]),
     release_read:($lane.read[$at-1]//null),
     next_read:($lane.read[$at]//null)} end) as $boundary |
  {stop:$lane.stop,ids:$actual,steps:($lane.steps//0),payload_equal:$payload,
   exact_through_eos:$text_exact,
   original_source_exact_through_eos:($text_exact and ($units|length)>0 and
     all($units[];.opening_exact and .authenticated)),
   first_wrong:(if $wrong==null and $lane.stop!=$target.expected_stop
     then {index:($actual|length),expected_id:null,actual_id:null,reason:"stop"} else $wrong end),
   first_wrong_original_address:($wrong_read.source//null),
   first_source_wrong:(first($units[].reads[]|select((.matches and .cursor)|not))//null),
   first_role:opening_role($actual),first_original_copy:(first($lane.read[]?|select(.kind==2))//null),
   first_registered_source:$units[0].source,
   copied_first_registered_source:($units[0]!=null and $units[0].reads[0].matches and $units[0].reads[0].cursor),
   units:$units,boundary:$boundary}
  end;

def stock_target($ref):
  {expected:$ref.stock.ids,expected_stop:$ref.stock.stop,expected_text:$ref.stock.text};
def grounded_target($ref; $arm):
  $ref.effective_grounded[(if $arm=="role-swap" or $arm=="pending-swap" then $arm else "nominal" end)] as $target |
  if $target==null then null else $target+{expected_stop:"eos"} end;

def expected_scope($ref; $arm):
  if $arm=="invalid" or $arm=="stock" then "defer"
  elif $arm=="scope-swap" then if $ref.admission=="take" then "defer" else "take" end
  else $ref.admission end;

def observed_scope($turn; $lanes):
  $turn.role_action_trace as $r | $r.bound_instruction as $b |
  if $turn==null then "unreached"
  elif $b!=null and $b.status!="native_fallback" then $b.status
  elif $r.routing.admission.target==1 or $lanes.mode=="learned" then "take"
  elif $r.routing.admission.target==0 and $r.fallback then "defer"
  elif $r.routing.clause.score!=null and $r.routing.clause.score.selected==null then "tie"
  elif $r.routing.clause!=null and $r.routing.clause.score==null then "no_binding"
  elif $r.routing.learned_admission then "no_match"
  else "stock_fallback" end;

def clean_turn($turn):
  {ids:$turn.reply_ids,prompt:$turn.prompt_ids,stop:$turn.stop,text:$turn.reply_text};

def natural_pair($ref; $axis):
  if $ref.cohort!="natural" or $ref.admission!="take" then null else
    [$ref.family,$ref.placement_name,$ref.admission,
     ($ref.role_mentioned_first==$ref.requested_role),
     (if $axis=="role" then $ref.requested_horizon else $ref.requested_role end)]
  end;

def expected_field_origins($arm):
  if $arm=="learned" then ["learned","learned","learned"]
  elif $arm=="learned-scope" then ["learned","supplied","supplied"]
  elif $arm=="learned-first-role" then ["supplied","learned","supplied"]
  elif $arm=="learned-pending" then ["supplied","supplied","learned"]
  else ["supplied","supplied","supplied"] end;

def grade_case($ref; $arm; $cohort; $pieces):
  .record as $run | $run.turns as $turns | $turns[0] as $first | $turns[1] as $second |
  require(.exit==0 and $run.schema=="uor-r4.uor-chat-discrete-script/1" and
    $run.protocol=="uor-r4.literal-role-dialogue/2" and $run.requested_turns==2 and
    ($turns|length)>=1 and ($turns|length)<=2 and
    [$turns[].user]==$ref.turns[:($turns|length)] and
    $first.prompt_ids==$ref.first_prompt;
    "invalid ordinary transcript identity or literal user scripts") |
  [$turns[] | require((.prompt_ids|type)=="array" and all(.prompt_ids[];word) and
        (.reply_text|type)=="string";"malformed integer prompt or visible reply") | lanes(.)] as $lanes |
  require($run.completed_turns==([$lanes[]|select(.returned.stop=="eos")]|length) and
    (($second!=null)==($first.stop=="eos"));
    "second turn does not follow the first generated EOS") |
  ($first.prompt_ids+$first.reply_ids) as $history | ($history|length) as $base |
  require($second==null or ($second.prompt_ids==($history+$ref.second_suffix) and
    ($second.role_action_trace==null or [$second.role_action_trace.user_start,$second.role_action_trace.user_end]==
      [$base+4,($second.prompt_ids|length)-6]));
      "second prompt does not preserve returned first-turn tokens and fixed suffix") |
  (clean_turn($first)==$ref.stock.earlier) as $history_same |
  ($second!=null) as $reached | $lanes[1] as $later |
  $second.role_action_trace as $trace |
  require(($trace.bound_instruction.field_origins==null) or ($cohort!="regress") or
    ($trace.bound_instruction.origin=="learned");"historical control consumed a supplied field") |
  require(($reached|not) or $cohort=="regress" or
    (if ($arm=="native" or $arm=="stock") then $trace.bound_instruction==null
     else $trace.bound_instruction.field_origins==expected_field_origins($arm) end);
    "observed instruction field origins differ from the registered arm") |
  (binding_addresses($ref;$trace;$second.prompt_ids;$pieces)) as $binding |
  ($ref.gold_binding | if .!=null then del(.first_role,.pending) else . end) as $original_binding_gold |
  ($original_binding_gold | if $arm=="scope-swap" and .!=null then
      .affirmed as $original | .affirmed=.excluded | .excluded=$original
    else . end) as $intervention_binding_gold |
  (observed_scope($second;$later)) as $status |
  (if $cohort=="regress" then null else $ref.admission end) as $registered_scope |
  (if $cohort=="regress" then null else expected_scope($ref;$arm) end) as $expected_scope |
  (stock_target($ref)) as $stock |
  (grounded_target($ref;"nominal")) as $nominal |
  (grounded_target($ref;$arm)) as $effective |
  (if $ref.admission=="take" then $nominal else $stock end) as $original_target |
  (if $expected_scope=="take" then $effective else $stock end) as $effective_target |
  (score($original_target;$later.first;$second.prompt_ids;$base;$reached)) as $first_score |
  (score($original_target;$later.returned;$second.prompt_ids;$base;$reached)) as $returned_score |
  (score($effective_target;$later.first;$second.prompt_ids;$base;$reached)) as $effective_first |
  (score($effective_target;$later.returned;$second.prompt_ids;$base;$reached)) as $effective_returned |
  (score($stock;$later.returned;$second.prompt_ids;$base;$reached)) as $stock_returned |
  require((($stock_returned.payload_equal|not) or $second.reply_text==$stock.expected_text);
    "returned stock IDs and stop match while visible stock differs") |
  require(all([$returned_score,$effective_returned,$stock_returned][] as $s |
       if $s==null or ($s.exact_through_eos|not) then true
       elif $s==$stock_returned then $second.reply_text==$stock.expected_text
       elif $s==$returned_score then $second.reply_text==$original_target.expected_text
       else $second.reply_text==$effective_target.expected_text end;.);
    "visible result contradicts exact returned token IDs") |
  ($trace.bound_instruction) as $bound |
  {id:$ref.id,arm:$arm,cohort:$cohort,fold:$ref.fold,
   family:$ref.family,fact:$ref.fact,order:$ref.order,wrapper:$ref.wrapper,placement:$ref.placement_name,
   role:$ref.requested_role,horizon:$ref.requested_horizon,
   role_mentioned_first:$ref.role_mentioned_first,referenced_mentioned_first:$ref.referenced_mentioned_first,
   admission_pair:$ref.admission_pair,role_pair:$ref.role_pair,pending_pair:$ref.pair,
   natural_role_pair:natural_pair($ref;"role"),natural_pending_pair:natural_pair($ref;"pending"),
   natural_group:$ref.natural_group, prior_take_unobserved:($ref.prior_take_unobserved//false),
   expected_scope:$registered_scope,intervention_scope:$expected_scope,observed_scope:$status,
   explicit_defer:($status=="defer"),zero_output_defer:($status=="defer" and $trace.fallback and $trace.steps==[]),
   strict_take:($status=="take" and $later.mode=="learned"),
   invalid_rejected:(($status=="invalid_binding" or $status=="ambiguous_binding") and $trace.fallback and $trace.steps==[]),
   scope_matches_original:(if $registered_scope==null then null else $status==$registered_scope end),
   bound:$bound,binding_raw_bytes:$binding,
   original_bound_locations_exact:($binding!=null and ($binding|del(.polarity))==$original_binding_gold),
   intervention_bound_locations_exact:($binding!=null and ($binding|del(.polarity))==$intervention_binding_gold),
   selected_role_matches_original:(($bound.first_role//$bound.fields.first_role)!=null and
     ($bound.first_role//$bound.fields.first_role)==$ref.requested_role),
   selected_pending_matches_original:(($bound.pending//$bound.fields.pending)!=null and
     ($bound.pending//$bound.fields.pending)==$ref.gold_binding.pending),
   genuine_history:$history_same,reached:$reached, retry:($later.retry!=null),
   first_turn:{output:clean_turn($first),first_steps:$lanes[0].first.steps,retry_steps:($lanes[0].retry.steps//0)},
   second_turn:{stop:$second.stop,first_steps:($later.first.steps//0),retry_steps:($later.retry.steps//0),
     returned_steps:($later.returned.steps//0)},
   first:$first_score,returned:$returned_score, effective_first:$effective_first,effective_returned:$effective_returned,
   stock_returned:$stock_returned,stock_expected_stop:$ref.stock.stop,
   historical_literal_eos_exact:($cohort=="regress" and $second.stop=="eos" and $second.reply_ids==$ref.expected),
   original_grounded_eos_exact:($history_same and $registered_scope=="take" and $status=="take" and $returned_score.original_source_exact_through_eos),
   original_defer_eos_exact:($history_same and $registered_scope=="defer" and $status=="defer" and $stock_returned.exact_through_eos),
   intervention_grounded_eos_exact:($history_same and $expected_scope=="take" and $status=="take" and $effective_returned.original_source_exact_through_eos)
  };

def grade($raw; $references; $arm; $cohort; $pieces):
  INDEX($references[];.id) as $by_id |
  require(($raw|length)>0 and ($raw|map(.id)|unique|length)==($raw|length);
      "missing or duplicate raw IDs") |
  [$raw[] | .id as $id | try (
    require($by_id[$id]!=null;"unregistered raw ID") |
    grade_case($by_id[$id];$arm;$cohort;$pieces)
  ) catch error($arm+"/"+$cohort+"/"+$id+": "+.)];
