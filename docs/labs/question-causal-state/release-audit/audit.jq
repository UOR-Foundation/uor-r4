# See README.md for dispatch, historical control and optional grade inputs.
include "common";

def arms: if $mode=="baseline" then ["baseline"] else ["baseline","signal","forced"] end;
def strip_step: del(.incoming_cursor,.lookup_cursor,.release_armed,.release_pending,.release_consumed);
def prior_shape:
  (.steps |= map(strip_step)) |
  (.passes |= map(del(.exhaustion,.release_pending_at_end) | .steps |= map(strip_step)));
def proposal_result:
  .proposal_raw | .[:14] + .[16:];
def native_emission:
  .raw == .proposal_raw and .source == .stock_source and .emitted == .stock_token;
def forced_emission:
  .action == "forced_eos" and .attempt_source == null and .source == null
  and .stock_token != 1 and .emitted == 1;
def release_copy($prompt):
  (.action | IN("entry_latch", "continue")) and .emitted == 16
  and .source != null and .source == .attempt_source and .source < ($prompt|length)
  and $prompt[.source] == 16;
def expected_step($d; $pass; $step; $active):
  $step.index as $i |
  (if $d.role=="home" then {action:"disabled", candidate:null}
   elif $step.stock_token==1 then {action:"native_eos", candidate:null}
   elif $active!=null then {action:"continue", candidate:($active+1)}
   elif $i<3 then {action:"before_slot", candidate:null}
   elif $i>3 then {action:"released", candidate:null}
   elif $pass.reply[:3]!=[2997,1541,435] then {action:"opener_mismatch", candidate:null}
   else {action:"entry_latch", candidate:$d.job_entry_start} end) as $decision |
  $decision.candidate as $source |
  (if $source==null then $decision.action
   elif $source>=($d.prompt|length) then "source_outside_prompt"
   elif protocol_boundary($d.prompt;$source) then "source_boundary"
   else $decision.action end) as $action |
  if $action|IN("entry_latch","continue") then
    {action:$action, attempt_source:$source, source:$source, emitted:$d.prompt[$source],
     active_after:(if $d.prompt[$source]==16 then null else $source end)}
  else
    {action:$action, attempt_source:$source, source:$step.stock_source,
     emitted:$step.stock_token, active_after:null}
  end;
def release_fields($incoming; $lookup; $pending; $consumed):
  .incoming_cursor == $incoming and .lookup_cursor == $lookup
  and .release_pending == $pending and .release_consumed == $consumed;
def track_native($step):
  if $step == null then null
  else {index:$step.index, incoming_cursor:($step.incoming_cursor // $step.cursor),
        lookup_cursor:($step.lookup_cursor // $step.cursor),
        proposal_source:$step.stock_source, proposal_token:$step.stock_token,
        action:$step.action, emitted:$step.emitted, actual_source:$step.source} end;

def audit_pass($d; $arm; $pass; $prior; $name):
  $d.prompt as $prompt |
  # The common 23-word validator normally expects one carried cursor. Put
  # the pre-lookup cursor there for its continuity check. Check both original
  # lookup words independently below, including where the signal clears them.
  ($pass | .steps |= map(.cursor = .incoming_cursor
    | .raw[14] = (.cursor // 4294967295)
    | .raw[15] = (if .cursor==null then 4294967295
        else ($prompt[.cursor+1] // 4294967295) end))) as $continuity |
  validate_steps($prompt; $continuity; $name) |
  require($pass.terminal == expected_terminal($pass.reply)
          and ($pass.missed|type) == "boolean";
          "invalid pass terminal \($name)") |
  (reduce $pass.steps[] as $s ({pending:false, changed:false, active:null, events:[]};
    . as $state |
    $s.index as $i |
    ($pass.steps[$i-1].source | if $i==0 then null else . end) as $incoming |
    ($state.pending and $arm!="baseline") as $consumed |
    (if $consumed and $arm=="signal" then null else $incoming end) as $lookup |
    ($prompt + $pass.reply[:$i]) as $context |
    $s.proposal_raw as $proposal |
    ($s|release_copy($prompt)) as $armed |
    (if $arm=="forced" and $consumed and $s.stock_token!=1 then
       {action:"forced_eos",attempt_source:null,source:null,emitted:1,active_after:null}
     else expected_step($d;$pass;$s;$state.active) end) as $expected |
    require(($s | release_fields($incoming;$lookup;$state.pending;$consumed))
            and $s.release_armed == $armed and $s.cursor == $lookup
            and ($s.raw[14]|word_option) == $lookup
            and ($s.raw[15]|word_option) == (if $lookup==null then null else $prompt[$lookup+1] end)
            and ($proposal|length) == 23 and all($proposal[]; is_u32)
            and $proposal[:21] == $s.raw[:21]
            and ($proposal[21]|word_option) == $s.stock_source and $proposal[22] == $s.stock_token
            and valid_source($context;$s.stock_source)
            and ($s.stock_source==null or $context[$s.stock_source]==$s.stock_token)
            and $s.empty_pass == (if $pass.empty_read then 1 else 0 end);
            "invalid release or native words \($name)/\($i)") |
    require($s.active_before==$state.active
            and ($s|{action,attempt_source,source,emitted,active_after})==$expected;
            "copy policy or active state differs \($name)/\($i)") |
    require($state.changed or $prior==null or ($consumed and $arm=="signal")
              or ($s.proposal_raw == $prior.steps[$i].proposal_raw
                  and $pass.reply[:$i] == $prior.reply[:$i]
                  and (if $consumed then true else
                         ($s|strip_step) == $prior.steps[$i]
                       end));
              "native prefix or pre-substitution proposal changed \($name)/\($i)") |
    require(if $consumed then
              $incoming != null and $prompt[$incoming] == 16
              and ($prior==null or $pass.reply[:$i]==$prior.reply[:$i])
              and $s.active_before == null and $s.active_after == null
              and (if $arm=="forced" and $s.stock_token!=1 then $s|forced_emission
                   else $s.action != "forced_eos" and ($s|native_emission) end)
            else $s.action != "forced_eos"
              and (if $state.changed then $s|native_emission else true end) end;
            "invalid release action \($name)/\($i)") |
    {pending:$armed, changed:($state.changed or $consumed), active:$expected.active_after,
     events:($state.events + (if $state.pending then [{
       decision:track_native($s), matched:track_native($prior.steps[$i]),
       same_history:($prior!=null and $pass.reply[:$i]==$prior.reply[:$i]),
       native_proposal_changed:(if $prior.steps[$i]==null then null
         else ($s|proposal_result) != ($prior.steps[$i]|proposal_result) end),
       same_proposed_token:(if $prior.steps[$i]==null then null else $s.stock_token==$prior.steps[$i].stock_token end),
       raw_native_proposal:$proposal, matched_raw_native_proposal:$prior.steps[$i].proposal_raw,
       source_suppressed:($consumed and $arm=="signal" and $lookup==null),
       substituted:($s.action=="forced_eos")
     }] else [] end))})) as $state |
  ($pass.reply|length) as $last |
  ($pass.steps[-1].source) as $incoming |
  ($pass.terminal == "exhausted" and $state.pending and $arm!="baseline") as $consumed |
  (if $consumed and $arm=="signal" then null else $incoming end) as $lookup |
  require($pass.release_pending_at_end == ($state.pending and $pass.terminal!="exhausted")
          and (if $pass.terminal == "exhausted" then
               $pass.exhaustion.index == $last
               and ($pass.exhaustion | release_fields($incoming;$lookup;$state.pending;$consumed))
             else $pass.exhaustion == null end);
          "invalid exhaustion or pending-at-terminal state \($name)") |
  require($prior==null or $state.changed or ($consumed and $arm=="signal")
          or ($pass.reply==$prior.reply and $pass.terminal==$prior.terminal
              and $pass.missed==$prior.missed);
          "unchanged generation stopped differently \($name)") |
  {discarded:$pass.discarded, events:$state.events, exhaustion:$pass.exhaustion,
   terminal:$pass.terminal, released:([$pass.steps[]|select(.release_armed)]|length),
   eos:([ $pass.steps[] | select(.emitted==1) | track_native(.) ][0])};

def audit_arm($d; $arm; $value; $old):
  ($d.id+"/"+$arm) as $name |
  ($value.passes|length) as $count |
  require(($value.passes|type)=="array" and ($count==1 or $count==2)
          and $value.empty_read_retry==($count==2) and $value.passes[0].missed==($count==2)
          and $value.passes[-1].reply==$value.reply and $value.passes[-1].steps==$value.steps;
          "invalid retained/retry projection \($name)") |
  [range(0;$count) as $i |
    $value.passes[$i] as $pass |
    require($pass.empty_read==($i==1) and $pass.discarded==($i==0 and $count==2);
            "invalid retry disposition \($name)/\($i)") |
    audit_pass($d;$arm;$pass;$old.passes[$i];"\($name)/\($i)")];

def audit_row($d; $p; $old):
  require(($d + {job_entry_start:$d.job_entry_start}|keys)==["id","job_entry_start","ordinary_reply","prompt","role"]
          and $p.prompt==$d.prompt and $old.prompt==$d.prompt and $old.role==$d.role
          and $old.lexical.reply==$d.ordinary_reply
          and all($d.prompt[];is_u32)
          and (if $d.role=="job" then ($d.job_entry_start|is_u32)
                   and $d.job_entry_start<($d.prompt|length)
               else $d.role=="home" and $d.job_entry_start==null end)
          and ($p.baseline|prior_shape)==$old.combined;
          "prior combined baseline or genuine prompt differs \($d.id)") |
  {id:$d.id, arms:(reduce arms[] as $arm ({}; .[$arm]=audit_arm($d;$arm;$p[$arm];$old.combined)))};

only_document("dispatch";$dispatch) as $packet |
require(($packet|keys)==["home_form","job_form","rows"]
        and $packet.home_form==1553 and $packet.job_form==1223; "unexpected writer packet") |
$packet.rows as $inputs |
require($mode=="baseline" or $mode=="comparison"; "mode must be baseline or comparison") |
only_document("predictions";$predictions) as $preds |
only_document("old combined";$prior) as $old |
([$inputs[].id]|sort) as $ids |
require($ids==([$preds[].id]|sort) and $ids==([$old[].id]|sort)
        and ($ids|length)==($ids|unique|length); "reached identity mismatch") |
(INDEX($preds[];.id)) as $p | (INDEX($old[];.id)) as $o |
[$inputs[] as $d | audit_row($d;$p[$d.id];$o[$d.id])] as $rows |
{reached:($rows|length), rows:$rows}
