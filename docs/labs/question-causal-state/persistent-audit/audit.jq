# See README.md for the fresh dispatch invocation.
include "common";

def arms: ["promoted","current","entry","continuation","combined"];
def policy($arm; $role):
  if $role == "job" then $arm else "promoted" end;
def stock($s; $action; $attempt):
  {action:$action, attempt_source:$attempt, active_after:null, source:$s.stock_source, emitted:$s.stock_token};
def candidate($s; $prompt; $source; $action; $latch):
  if $source == null then stock($s;"source_missing";null)
  elif $source >= ($prompt|length) then stock($s;"source_outside_prompt";$source)
  elif protocol_boundary($prompt;$source) then stock($s;"source_boundary";$source)
  else
    {action:$action, attempt_source:$source, source:$source, emitted:$prompt[$source],
     active_after:(if $latch and $prompt[$source] != 16 then $source else null end)}
  end;
def replay_step($policy; $d; $pass; $s; $state):
  $d.prompt as $prompt |
  (if $policy == "promoted" then stock($s;"disabled";null)
   elif $policy == "current" then
     if $state.current_used then stock($s;"current_used";null)
     elif $s.stock_source != null and $s.stock_source == $s.cursor and $s.stock_source < ($prompt|length) then
       ($s.stock_source+1) as $next |
       if $next >= ($prompt|length) then stock($s;"source_outside_prompt";$next)
       else stock($s;"current_advance";$next) + {source:$next,emitted:$prompt[$next]} end
     else stock($s;"current_untriggered";null) end
   elif $s.stock_token == 1 then stock($s;"native_eos";null)
   elif $s.index < 3 then stock($s;"before_slot";null)
   elif $s.index == 3 then
     if $pass.reply[:3] != [2997,1541,435] then stock($s;"opener_mismatch";null)
     elif $policy == "entry" then candidate($s;$prompt;$d.job_entry_start;"entry";false)
     elif $policy == "combined" then candidate($s;$prompt;$d.job_entry_start;"entry_latch";true)
     else candidate($s;$prompt;$s.stock_source;"latch";true)
     end
   elif $state.active != null then candidate($s;$prompt;($state.active+1);"continue";true)
   else stock($s;"released";null) end) as $expected |
  $expected + {current_used:($state.current_used or ($policy=="current" and $expected.attempt_source!=null))};
def source_class($prompt; $source):
  if $source == null then null
  elif $source >= ($prompt|length) then "generated_prefix"
  else
    [range(0;$source+1) |
      if sequence_at($prompt;.;[55,2728,28]) then "user"
      elif sequence_at($prompt;.;[35,560,652,714,28]) then "assistant" else empty end] |
    if length == 0 then "first_user_frame"
    elif length == 1 then "first_user"
    elif length == 2 then "assistant_history"
    else "question_turn" end
  end;
def evidence_step($prompt; $s):
  if $s == null then null else
    {i:$s.index, cursor:$s.cursor, action:$s.action, attempt_source:$s.attempt_source,
     active_before:$s.active_before, active_after:$s.active_after,
     proposal:{source:$s.stock_source,token:$s.stock_token,region:source_class($prompt;$s.stock_source),
               entry:$s.proposal_raw[16:21],kind:$s.proposal_raw[0]},
     actual:{source:$s.source,token:$s.emitted,region:source_class($prompt;$s.source),
             entry:$s.raw[16:21],
             cause:(if ($s.action|IN("entry","entry_latch","continue","current_advance")) then $s.action
                    else "native" end)}}
  end;
def validate_pass($d; $pass; $baseline; $policy; $name):
  validate_steps($d.prompt; $pass; $name) |
  require($pass.terminal == expected_terminal($pass.reply)
          and ($pass.missed|type) == "boolean"; "invalid pass ending \($name)") |
  (reduce $pass.steps[] as $s ({active:null,current_used:false,shared_prefix:true};
    . as $state | $s.index as $i | ($d.prompt + $pass.reply[:$i]) as $context |
    $s.proposal_raw as $proposal |
    require(($proposal|length) == 23 and all($proposal[]; is_u32)
            and $proposal[:21] == $s.raw[:21]
            and ($proposal[21]|word_option) == $s.stock_source and $proposal[22] == $s.stock_token
            and valid_source($context;$s.stock_source)
            and ($s.stock_source == null or $context[$s.stock_source] == $s.stock_token)
            and $s.empty_pass == (if $pass.empty_read then 1 else 0 end)
            and ($baseline == null or (.shared_prefix|not)
              or $baseline.steps[$i].raw == $proposal);
            "inconsistent native proposal \($name)/\($i)") |
    replay_step($policy;$d;$pass;$s;$state) as $expected |
    require($s.active_before == .active and $s.active_after == $expected.active_after
            and $s.attempt_source == $expected.attempt_source and $s.action == $expected.action
            and $s.source == $expected.source and $s.emitted == $expected.emitted
            and (($s.stock_token != 1 or $policy == "current") or $s.emitted == 1);
            "inconsistent gate/actual emission \($name)/\($i), expected \($expected|tojson)") |
    {active:$expected.active_after, current_used:$expected.current_used,
     shared_prefix:(.shared_prefix and $s.raw == $proposal)})) as $verified |
  require($baseline==null or ($verified.shared_prefix|not)
          or (($pass.reply|length) == ($baseline.reply|length) and $pass.missed==$baseline.missed);
          "unaltered path changes termination or retry \($name)");

def audit_arm($d; $grade; $name; $arm; $baseline):
  ($d.id + "/" + $name) as $label | policy($name;$d.role) as $policy |
  ($arm.passes|length) as $count |
  require(($arm.passes|type) == "array" and ($count == 1 or $count == 2)
          and $arm.empty_read_retry == ($count == 2)
          and $arm.passes[0].missed == ($count == 2)
          and $arm.passes[-1].reply == $arm.reply and $arm.passes[-1].steps == $arm.steps;
          "invalid retained/retry pass \($label)") |
  reduce range(0;$count) as $i (.;
    $arm.passes[$i] as $pass |
    require($pass.empty_read == ($i == 1) and $pass.discarded == ($i == 0 and $count == 2);
            "wrong pass disposition \($label)/\($i)") |
    validate_pass($d;$pass;$baseline.passes[$i];$policy;"\($label)/\($i)")) |
  score($arm;$grade.gold) as $score | $grade[$name] as $reported |
  require($arm.reply == $reported.reply and $score.first == $reported.first
          and $score.exact == $reported.exact and ($score.terminal=="eos") == $reported.ended_eos
          and $score.actual == $reported.actual and $score.expected == $reported.expected;
          "grade disagreement \($label)") |
  $score + {first_step:(if $score.first==null then null else evidence_step($d.prompt;$arm.steps[$score.first]) end),
    triplet:[range(3;6)|evidence_step($d.prompt;$arm.steps[.])],
    passes:[$arm.passes[] |
      {discarded, empty_read, missed, terminal, tokens:(.reply|length),
       eos:[.steps[] | select(.stock_token==1 or .emitted==1) | evidence_step($d.prompt;.)],
       actions:(.steps | group_by(.action) | map({key:.[0].action,value:length}) | from_entries),
       first_binding:([.steps[]|select(.action|IN("entry","entry_latch","latch","current_advance"))][0]
                      | evidence_step($d.prompt;.))}]};

def audit_row($d; $g; $p; $stock):
  require(($d.role=="home" or $d.role=="job") and $p.role == $d.role and $g.role == $d.role
          and $p.prompt == $d.prompt and $stock.prompt == $d.prompt and valid_gold($g.gold)
          and all($d.prompt[]; is_u32)
          and ($d.role=="home" or (($d.job_entry_start|is_u32) and $d.job_entry_start < ($d.prompt|length)));
          "invalid dispatch binding \($d.id)") |
  require($p.promoted_forms == $stock.promoted_forms
          and $p.promoted_forms[0] == (if $d.role=="job" then 1223 else 1553 end)
          and $p.lexical.reply == $d.ordinary_reply
          and projected($p.lexical) == projected($stock.lexical)
          and projected($p.promoted) == projected($stock.promoted)
          and projected($p.current) == projected($stock.current);
          "independent stock/current raw replay differs \($d.id)") |
  require($d.role!="home" or all(arms[]; $p[.] == $p.promoted); "home arms differ \($d.id)") |
  (reduce arms[] as $arm ({}; .[$arm] = audit_arm($d;$g;$arm;$p[$arm];$p.promoted))) as $report |
  $report.promoted.first as $i |
  {id:$d.id,role:$d.role,cohort:$g.cohort,wording:$g.wording,
   supplied_entry:$d.job_entry_start,arms:$report,
   matched_11_12_11:($d.role=="job" and $i==4 and $report.current.first==5
     and $p.promoted.steps[4].cursor==11 and $p.promoted.steps[4].source==11
     and [$p.current.steps[3:6][].source]==[11,12,11]
     and $p.current.steps[4].action=="current_advance")};

only_document("grades";$grades).rows as $all |
only_document("dispatch";$dispatch) as $packet |
require($packet.job_form==1223 and $packet.home_form==1553; "unexpected promoted forms") |
$packet.rows as $inputs |
only_document("predictions";$predictions) as $preds |
only_document("stock observer";$stock) as $stock_rows |
([$all[]|select(.reached)|.id]|sort) as $ids |
require($ids == ([$inputs[].id]|sort) and $ids == ([$preds[].id]|sort)
        and $ids == ([$stock_rows[].id]|sort)
        and ($ids|length)==($ids|unique|length)
        and ($all|length)==([$all[].id]|unique|length); "reached identity mismatch") |
(INDEX($all[]; .id)) as $g | (INDEX($preds[]; .id)) as $p | (INDEX($stock_rows[]; .id)) as $s |
[$inputs[] as $d | audit_row($d;$g[$d.id];$p[$d.id];$s[$d.id])] as $rows |
{attempted:($all|length), reached:($rows|length),
 unreached:[$all[]|select(.reached|not)|{id,role,cohort,stop}],
 matched_11_12_11:[$rows[]|select(.matched_11_12_11)|.id],
 rows:$rows}
