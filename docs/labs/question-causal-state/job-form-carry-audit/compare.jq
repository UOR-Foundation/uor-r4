include "common";
include "events";
include "probe";
include "carry";

def policies: ["baseline","job-neutral","form","history","both"];
def strip_carry: .passes |= map(del(.job_carry));
def retry_envelope($arm;$name):
  ($arm.passes|length) as $n | $arm.passes[-1] as $r |
  require(($n==1 or $n==2) and $arm.empty_read_retry==($n==2) and
    $arm.passes[0].unresolved_missed==($n==2) and $arm.passes[0].discarded==($n==2) and
    ($arm.passes[0].empty_read|not) and $r.empty_read==($n==2) and ($r.discarded|not) and
    $r.steps==$arm.steps and $r.reply==$arm.reply and all($arm.passes[];.retry_policy=="selective");
    "selective retry envelope changed \($name)");
def emitted_step($d;$pass;$i):
  $pass.steps[$i] as $s |
  ($d.prompt+$pass.reply[:$i]) as $ctx |
  ($s.proposal_raw|length)==23 and all($s.proposal_raw[];is_u32) and
  $s.raw[:21]==$s.proposal_raw[:21] and
  $s.incoming_cursor==(if $i==0 then null else $pass.steps[$i-1].source end) and
  $s.lookup_cursor==$s.incoming_cursor and $s.cursor==$s.lookup_cursor and
  ($s.proposal_raw[21]|word_option)==$s.stock_source and $s.proposal_raw[22]==$s.stock_token and
  valid_source($ctx;$s.stock_source) and ($s.stock_source==null or $ctx[$s.stock_source]==$s.stock_token);
def fixed_prefix($pass;$control;$policy;$name):
  $pass.job_carry as $carry |
  if $control==null then .
  elif $carry==null or ($policy|IN("baseline","job-neutral")) then
    require(($pass|del(.job_carry))==$control; "pass changed without active carry \($name)")
  else
    $pass.home_span.release_index as $seed |
    require($seed!=null and $control.home_span.release_index==$seed and
       $pass.steps[:$seed+1]==$control.steps[:$seed+1] and
       $pass.reply[:$seed+1]==$control.reply[:$seed+1] and
       $pass.home_span==$control.home_span and $pass.home_gate==$control.home_gate and
       $pass.home_entry==$control.home_entry and $pass.form_lookup==$control.form_lookup and
       $pass.home_release_lookup==$control.home_release_lookup and $pass.post_home_probe==$control.post_home_probe;
       "prefix or selected native carry anchor changed \($name)")
  end;
def audit_arm($d;$arm;$control;$frozen;$route;$policy;$name):
  retry_envelope($arm;$name) |
  require($arm.form_route==$route and
    (($arm.passes|length)==($control.passes|length) or $arm.passes[0].job_carry!=null);
    "upstream form route or retry changed \($name)") |
  reduce range(0;$arm.passes|length) as $i (.;
    $arm.passes[$i] as $pass | ($name+"/"+($i|tostring)) as $who |
    validate_steps($d.prompt;$pass;$who) |
    require($pass.terminal==expected_terminal($pass.reply) and
        all(range(0;$pass.steps|length);emitted_step($d;$pass;.));
        "native step or terminal record differs \($who)") |
    fixed_prefix($pass;$control.passes[$i];$policy;$who) |
    verify_probe($d;$pass;$frozen.passes[$i];(if $policy=="baseline" then "baseline" else "job-neutral" end);$who) |
    verify_carry($d;$pass;$route;$policy;$who));
def observed_steps:
  [.[]|{index,emitted,source,kind,form,entry,incoming_cursor,lookup_cursor,proposal_raw,action}];
def receipt($arm):
  {reply:$arm.reply,form_route:$arm.form_route,steps:($arm.steps|observed_steps),
   passes:[$arm.passes[]|{reply,steps:(.steps|observed_steps),discarded,empty_read,
      retry_policy,terminal,home_entry,home_span,home_release_lookup,post_home_probe,job_carry,miss_events}]};

only_document("dispatch";$dispatch) as $d |
only_document("prior baseline";$prior_baseline) as $old_b |
only_document("prior job-neutral";$prior_job) as $old_j |
only_document("predictions";$predictions) as $p |
([$d.rows[].id]|sort) as $ids |
require(($d|keys)==["home_form","job_form","rows"] and $d.job_form==1223 and $d.home_form==1553 and
    $ids==($ids|unique) and $ids==([$old_b[].id]|sort) and $ids==([$old_j[].id]|sort) and
    ($p|keys)==(policies|sort) and all($p[];([.[].id]|sort)==$ids);"policy or input identities differ") |
(INDEX($old_b[];.id)) as $old_b | (INDEX($old_j[];.id)) as $old_j |
($p|with_entries(.value|=INDEX(.[];.id))) as $by |
[$d.rows[] as $d |
  (reduce policies[] as $p ({}; .[$p]=$by[$p][$d.id].baseline)) as $traces |
  require(($d|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
    $d.role=="job" and ($d.job_entry_start|is_u32) and ($d.home_entry_start|is_u32) and
    all(policies[]; . as $p | $by[$p][$d.id].prompt==$d.prompt and
      ($by[$p][$d.id]|keys)==["baseline","id","prompt"]) and
    $old_b[$d.id].prompt==$d.prompt and $old_j[$d.id].prompt==$d.prompt and
    ($traces.baseline|strip_carry)==$old_b[$d.id].baseline and
    ($traces["job-neutral"]|strip_carry)==$old_j[$d.id].baseline;
    "prior Nothing or prior supplied opener parity failed \($d.id)") |
  reduce policies[] as $p (.;
     (if $p=="baseline" then $old_b[$d.id].baseline else $old_j[$d.id].baseline end) as $control |
     audit_arm($d;$traces[$p];$control;$old_b[$d.id].baseline;$traces.baseline.form_route;$p;"\($d.id)/\($p)")) |
  {id:$d.id,arms:($traces|with_entries(.value|=receipt(.)))}] |
{reached:length,rows:.}
