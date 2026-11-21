include "common";
include "events";
include "probe";

def policies: ["baseline","empty-neutral","eos-nothing","job-nothing","eos-neutral",
               "job-neutral","both-neutral","both-neutral-reversed"];
def strip_probe: del(.form_route)|.passes |= map(del(.post_home_probe));
def arm_retry($arm;$name):
  ($arm.passes|length) as $n | $arm.passes[-1] as $retained |
  require(($n==1 or $n==2) and $arm.empty_read_retry==($n==2) and
    $arm.passes[0].unresolved_missed==($n==2) and $arm.passes[0].discarded==($n==2) and
    ($arm.passes[0].empty_read|not) and $retained.empty_read==($n==2) and ($retained.discarded|not) and
    $retained.reply==$arm.reply and $retained.steps==$arm.steps and
    all($arm.passes[];.retry_policy=="selective");"selective retry changed \($name)");
def verify_events($d;$pass;$name):
  ($pass.miss_events) as $ev |
  require(($ev|type)=="array" and $pass.missed==(($ev|length)>0) and
    $pass.unresolved_missed==any($ev[];.resolution=="unresolved") and
    ([$ev[].index]|sort)==[$ev[].index] and
    ([$ev[]|[.index,.tier,.form,.history,.tail,.empty]]|unique|length)==($ev|length);
    "unresolved miss aggregate changed \($name)") |
  reduce $ev[] as $event (.;
    if $event.index==$pass.home_span.release_index then
      prove_event($d;($pass|.form_lookup=.home_release_lookup);$event;$name)
    else prove_event($d;$pass;$event;$name) end);
def emitted_step($d;$pass;$i):
  $pass.steps[$i] as $s |
  ($d.prompt+$pass.reply[:$i]) as $context |
  ($s.proposal_raw|length)==23 and all($s.proposal_raw[];is_u32) and
  $s.raw[:21]==$s.proposal_raw[:21] and
  $s.incoming_cursor==(if $i==0 then null else $pass.steps[$i-1].source end) and
  $s.lookup_cursor==$s.incoming_cursor and $s.cursor==$s.lookup_cursor and
  ($s.proposal_raw[21]|word_option)==$s.stock_source and $s.proposal_raw[22]==$s.stock_token and
  valid_source($context;$s.stock_source) and ($s.stock_source==null or $context[$s.stock_source]==$s.stock_token);
def fixed_transition($d;$pass;$old;$name):
  validate_steps($d.prompt;$pass;$name) |
  verify_events($d;$pass;$name) |
  require($pass.terminal==expected_terminal($pass.reply) and
    all(range(0;$pass.steps|length);emitted_step($d;$pass;.));
    "native steps or terminal differ \($name)") |
  if $old==null then .
  elif $pass.home_span.release_index==null then
    require(($pass|del(.post_home_probe))==($old|del(.post_home_probe));"changed pass without post-home decision \($name)")
  else
    $pass.home_span.release_index as $release |
    require($old.home_span.release_index==$release and
      $pass.steps[:$release]==$old.steps[:$release] and $pass.reply[:$release]==$old.reply[:$release] and
      $pass.home_span==$old.home_span and $pass.home_entry==$old.home_entry and
      $pass.home_gate==$old.home_gate and $pass.form_lookup==$old.form_lookup;
      "pre-decision native prefix or span changed \($name)")
  end;
def route_binding($arm;$base;$name):
  $arm.form_route as $r |
  require($r==$base.form_route and
    $r.promoted_forms==([1223]+[$r.unpromoted_forms[]|select(.!=1223)]) and
    ($r.promoted_forms|length)==($r.promoted_forms|unique|length) and
    [$r.candidate_words[].id]==$r.promoted_forms and [$r.carrier_forms[].id]==[1223,9] and
    all(($r.candidate_words+$r.carrier_forms)[]; . as $form |
      ($form.id|is_u32) and ($form.words|length)==14 and all($form.words[];is_u32) and
      all($r.carrier_forms[]; .id!=$form.id or .words==$form.words)) and
    all($arm.passes[]; (.form_lookup==null or .form_lookup.original_forms==$r.promoted_forms) and
                       (.post_home_probe==null or .post_home_probe.original_forms==$r.promoted_forms));
    "promoted form ID and native carrier address binding changed \($name)");
def audit_arm($d;$arm;$old;$policy;$name):
  arm_retry($arm;$name) | route_binding($arm;$old;$name) |
  require(($arm.passes|length)==($old.passes|length) or $arm.passes[0].home_span.release_index!=null;
    "selective retry changed before the intervention \($name)") |
  reduce range(0;$arm.passes|length) as $i (.;
    $arm.passes[$i] as $pass |
    fixed_transition($d;$pass;$old.passes[$i];"\($name)/\($i)") |
    verify_probe($d;$pass;$old.passes[$i];$policy;"\($name)/\($i)"));
def receipt($trace):
  {reply:$trace.reply,form_route:$trace.form_route,
   steps:[$trace.steps[]|{index,emitted,source,kind,form,entry,incoming_cursor,lookup_cursor,proposal_raw,action}],
   passes:[$trace.passes[]|{discarded,empty_read,retry_policy,terminal,
      home_entry,home_span,home_release_lookup,post_home_probe}]};

only_document("dispatch";$dispatch) as $d |
only_document("prior";$prior) as $old |
only_document("predictions";$predictions) as $p |
([$d.rows[].id]|sort) as $ids |
require(($d|keys)==["home_form","job_form","rows"] and $d.job_form==1223 and $d.home_form==1553 and
   $ids==($ids|unique) and $ids==([$old[].id]|sort) and
   ($p|keys)==(policies|sort) and all($p[]; ([.[].id]|sort)==$ids); "policy or writer identities differ") |
(INDEX($old[];.id)) as $old |
($p|with_entries(.value|=INDEX(.[];.id))) as $by |
[$d.rows[] as $d |
  (reduce policies[] as $p ({}; .[$p]=$by[$p][$d.id].baseline)) as $traces |
  require(($d|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
    $d.role=="job" and ($d.job_entry_start|is_u32) and ($d.home_entry_start|is_u32) and
    all(policies[]; . as $p | $by[$p][$d.id].prompt==$d.prompt and
      ($by[$p][$d.id]|keys)==["baseline","id","prompt"]) and
    $old[$d.id].prompt==$d.prompt and ($traces.baseline|strip_probe)==$old[$d.id].baseline;
    "prior combined projection or prompt differs \($d.id)") |
  reduce policies[] as $p (.;
    audit_arm($d;$traces[$p];$traces.baseline;$p;"\($d.id)/\($p)")) |
  {id:$d.id,arms:($traces|with_entries(.value|=receipt(.)))}] |
{reached:length,rows:.}
