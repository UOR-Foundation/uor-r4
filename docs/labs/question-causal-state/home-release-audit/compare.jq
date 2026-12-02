include "common";
include "events";
include "lookup";
include "span";

def policies: ["baseline","copy","release","both"];
def copy_flag($p): $p=="copy" or $p=="both";
def release_flag($p): $p=="release" or $p=="both";
def old_pass: del(.home_span,.home_release_lookup);
def old_trace: .passes |= map(old_pass);
def retained($trace): $trace.passes[-1];
def retry_envelope($trace;$name):
  ($trace.passes|length) as $n | retained($trace) as $r |
  require(($n==1 or $n==2) and $trace.empty_read_retry==($n==2) and
    $trace.passes[0].unresolved_missed==($n==2) and $trace.passes[0].discarded==($n==2) and
    ($trace.passes[0].empty_read|not) and $r.empty_read==($n==2) and ($r.discarded|not) and
    $r.reply==$trace.reply and $r.steps==$trace.steps and all($trace.passes[];.retry_policy=="selective");
    "selective retry envelope changed \($name)");
def actual_step($context;$s):
  ($s.proposal_raw|length)==23 and all($s.proposal_raw[];is_u32) and
  $s.proposal_raw[:21]==$s.raw[:21] and
  ($s.proposal_raw[21]|word_option)==$s.stock_source and $s.proposal_raw[22]==$s.stock_token and
  valid_source($context;$s.stock_source) and ($s.stock_source==null or $context[$s.stock_source]==$s.stock_token);
def trigger($pass;$effect):
  if $effect=="copy" then ([ $pass.home_span.events[] | select(.copy_action=="native_next")|.index ][0] // null)
  else $pass.home_span.release_index end;
def without_policy: del(.home_span.policy,.home_span.copy_enabled,.home_span.release_enabled,
                         .home_span.release_index,.home_span.release_pending_at_end);

def compare_pass($base;$change;$effect;$name):
  trigger($change;$effect) as $index |
  if $index==null then
     require(($base|without_policy)==($change|without_policy);
        "pass changed without an active intervention \($name)")
  else
     require($base.steps[:$index]==$change.steps[:$index] and
             $base.reply[:$index]==$change.reply[:$index] and
             $base.home_entry==$change.home_entry and $base.home_gate==$change.home_gate and
             $base.form_lookup==$change.form_lookup and
             [$base.home_span.events[]|select(.index<$index)]==
             [$change.home_span.events[]|select(.index<$index)];
          "pre-intervention tokens, cursors or state changed \($name)") |
     if $effect=="copy" then
       require($base.steps[$index].proposal_raw==$change.steps[$index].proposal_raw;
         "copy substituted its native proposal \($name)")
     else . end
  end;
def compare_arms($base;$change;$effect;$name):
  require(($base.passes|length)==($change.passes|length) or trigger($change.passes[0];$effect)!=null;
    "retry changed before an intervention \($name)") |
  reduce range(0;[($base.passes|length),($change.passes|length)]|min) as $i (.;
     compare_pass($base.passes[$i];$change.passes[$i];$effect;"\($name)/\($i)"));

def audit_pass($d;$pass;$policy;$name):
  validate_steps($d.prompt;$pass;$name) |
  audit_events($d;$pass;$name) |
  require($pass.terminal==expected_terminal($pass.reply) and
    all(range(0;$pass.steps|length); . as $j | $pass.steps[$j] |
      .incoming_cursor==(if $j==0 then null else $pass.steps[$j-1].source end) and
      .lookup_cursor==.incoming_cursor and .cursor==.lookup_cursor and
      actual_step($d.prompt+$pass.reply[:$j];.) and
      (if $pass.home_entry.rebased and $j>$pass.home_entry.index then
         history_symbols($pass.steps[:$j]) as $syms |
         (.raw[6:14]==row_history($syms;"own") or
          (.kind==1 and $syms[-1]==4096 and .raw[15]!=4294967295 and
           .raw[5]==.raw[15] and .raw[6:14]==[0,0,0,0,0,0,0,0]))
       else true end));
    "native step or terminal differs \($name)") |
  check_span($d;$pass;$policy;$name) |
  verify_release($d;$pass;$name);
def receipt($trace):
  {reply:$trace.reply,
   steps:[$trace.steps[]|{index,emitted,source,kind,form,entry,incoming_cursor,lookup_cursor,proposal_raw,action}],
   passes:[$trace.passes[]|{discarded,empty_read,retry_policy,terminal,
      home_entry,home_span,home_release_lookup}]};

only_document("dispatch";$dispatch) as $d |
only_document("prior";$prior) as $old |
only_document("baseline";$baseline) as $b |
only_document("copy";$copy) as $c |
only_document("release";$release) as $r |
only_document("both";$both) as $j |
([$d.rows[].id]|sort) as $ids |
require(($d|keys)==["home_form","job_form","rows"] and $d.job_form==1223 and $d.home_form==1553
  and $ids==($ids|unique) and all($old,$b,$c,$r,$j; ([.[].id]|sort)==$ids);
  "policy or writer identities differ") |
(INDEX($old[];.id)) as $old |
({baseline:INDEX($b[];.id),copy:INDEX($c[];.id),release:INDEX($r[];.id),both:INDEX($j[];.id)}) as $by |
[$d.rows[] as $d |
  (reduce policies[] as $p ({}; .[$p]=$by[$p][$d.id].baseline)) as $traces |
  require(($d|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
    $d.role=="job" and ($d.job_entry_start|is_u32) and ($d.home_entry_start|is_u32) and
    all(policies[]; . as $p | $by[$p][$d.id].prompt==$d.prompt and
      ($by[$p][$d.id]|keys)==["baseline","id","prompt"]) and
    $old[$d.id].prompt==$d.prompt and ($traces.baseline|old_trace)==$old[$d.id].baseline;
    "prior home-entry projection or prompt differs \($d.id)") |
  reduce policies[] as $p (.;
    ($d.id+"/"+$p) as $name |
    retry_envelope($traces[$p];$name) |
    reduce range(0;$traces[$p].passes|length) as $i (.;
        audit_pass($d;$traces[$p].passes[$i];$p;"\($name)/\($i)"))) |
  compare_arms($traces.baseline;$traces.copy;"copy";$d.id+"/copy") |
  compare_arms($traces.baseline;$traces.release;"release";$d.id+"/release") |
  compare_arms($traces.copy;$traces.both;"release";$d.id+"/both/release") |
  compare_arms($traces.release;$traces.both;"copy";$d.id+"/both/copy") |
  {id:$d.id,arms:($traces|with_entries(.value|=receipt(.)))}] |
{reached:length,rows:.}
