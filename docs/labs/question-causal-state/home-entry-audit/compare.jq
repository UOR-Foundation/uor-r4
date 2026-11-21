include "common";
include "events";

def states: ["baseline","nothing","home"];
def prior_pass: del(.home_entry,.home_gate);
def prior_arm: .passes |= map(prior_pass);
def actual_job_period($prompt):
  .release_armed and (.action|IN("entry_latch","continue")) and
  .emitted==16 and .source!=null and .source==.attempt_source and
  .source<($prompt|length) and $prompt[.source]==16;
def opener_prefix($pass;$k;$n):
  $pass.reply[$k:$k+$n]==([617,2097,315][:$n]) and
  all($pass.steps[$k:$k+$n][];
    .raw==.proposal_raw and .stock_token==.emitted and .stock_source==.source);
def home_gate($d;$pass;$policy):
  ([$pass.steps[]|select(actual_job_period($d.prompt))][0].index) as $period |
  (if $period==null then 0 else ([range(1;4)|select(opener_prefix($pass;$period+1;.))][-1] // 0) end) as $n |
  (if $period==null or $n!=3 then null
   else ($period+4) as $i |
     if $i<($pass.steps|length) or ($i==($pass.steps|length) and $pass.terminal=="exhausted")
     then {index:$i,job_period_index:$period} else null end end) as $event |
  {event:$event, gate:{policy:$policy,requested_source:$d.home_entry_start,
    job_period_index:$period,opener_matched:$n,
    phase:(if $event!=null then "decided"
        elif $period==null then "dormant"
        elif $n==3 then "ready"
        elif $period+1+$n<($pass.steps|length) then "closed"
        else "opening" end)}};
def selected_next($d;$s):
  $s!=null and $s.kind<2 and $s.entry==[3,0,0,0,0] and
  $s.lookup_cursor!=null and $s.stock_source!=null and
  $s.stock_source==$s.lookup_cursor+1 and $s.stock_source<($d.prompt|length) and
  $s.stock_token==$d.prompt[$s.stock_source];
def retry_projection($trace;$name):
  ($trace.passes|length) as $n | $trace.passes[-1] as $last |
  require(($n==1 or $n==2) and $trace.empty_read_retry==($n==2) and
     $trace.passes[0].unresolved_missed==($n==2) and
     $last.reply==$trace.reply and $last.steps==$trace.steps and
     ($last.discarded|not) and $last.empty_read==($n==2) and
     ($trace.passes[0].empty_read|not) and
     $trace.passes[0].discarded==($n==2) and
     all($trace.passes[];.retry_policy=="selective");"invalid selective retry envelope \($name)");
def suffix($pass;$event):
  if $event==null then null else
    [$pass.steps[$event.index:][] | {index,incoming_cursor,lookup_cursor,
       proposed_source:.stock_source,proposed_token:.stock_token,
       source,emitted,entry,action,kind}] end;

def audit_pass($d;$pass;$policy;$name):
  $pass.home_entry as $event |
  home_gate($d;$pass;$policy) as $expected |
  $expected.event as $want |
  validate_steps($d.prompt;$pass;$name) |
  audit_events($d;$pass;$name) |
  require($pass.terminal==expected_terminal($pass.reply) and
      $pass.home_gate==$expected.gate and (($event==null)==($want==null)) and
      all(range(0;$pass.steps|length); . as $j | $pass.steps[$j] |
       .incoming_cursor==(if $j==0 then null else $pass.steps[$j-1].source end) and
       .lookup_cursor==.incoming_cursor and .cursor==.lookup_cursor and
       (.proposal_raw|length)==23 and all(.proposal_raw[];is_u32) and
       .raw[:21]==.proposal_raw[:21] and
       (.proposal_raw[21]|word_option)==.stock_source and .proposal_raw[22]==.stock_token and
       (if $event!=null and $j>$event.index then
          history_symbols($pass.steps[:$j]) as $symbols |
          .raw==.proposal_raw and
          (.raw[6:14]==row_history($symbols;"own") or
           (.kind==1 and $symbols[-1]==4096 and .raw[15]!=4294967295 and
            .raw[5]==.raw[15] and .raw[6:14]==[0,0,0,0,0,0,0,0]))
        else true end));
      "invalid native terminal or opener guard \($name)") |
  if $event==null then .
  else
    $pass.steps[$want.index] as $s |
    selected_next($d;$s) as $is_next |
    require($event.index==$want.index and $event.job_period_index==$want.job_period_index and
       $event.requested_source==$d.home_entry_start and
       (if $s==null then
          $event.action=="exhausted" and ($event.eligible|not) and ($event.rebased|not)
          and $event.actual_source==null and $event.actual_token==null
        else
          $event.incoming_cursor==$s.incoming_cursor and $event.lookup_cursor==$s.lookup_cursor and
          $event.inherited_source==$s.stock_source and $event.inherited_token==$s.stock_token and
          $event.actual_source==$s.source and $event.actual_token==$s.emitted and
          ($event.eligible|type)=="boolean" and ($event.rebased|type)=="boolean" and
          $event.eligible==$is_next and
          $event.action==(if $is_next then (if $policy=="rebase" then "rebased" else "inherited" end)
              elif $s.kind>=2 then "non_form"
              elif $s.entry!=[3,0,0,0,0] then "non_next"
              else "source_mismatch" end) and
          $event.rebased==($event.eligible and $policy=="rebase") and
          (if $event.rebased then
            $event.actual_source==$event.requested_source and
            $event.actual_token==$d.prompt[$event.requested_source] and
            $event.replacement_cursor+1==$event.requested_source and
            $s.raw[:21]==$s.proposal_raw[:21]
           else $event.replacement_cursor==null end)
        end);
        "home entry changed an unauthorized decision or source \($name)")
  end;

def compare_pass($a;$b;$name):
  $a.home_entry as $base | $b.home_entry as $candidate |
  if $base==null or ($candidate.rebased|not) then
    require(($a|del(.home_gate.policy))==($b|del(.home_gate.policy));"pass changed without rebasing \($name)")
  else
    $candidate.index as $i |
    require($a.steps[:$i]==$b.steps[:$i] and $a.reply[:$i]==$b.reply[:$i] and
       $base.eligible and ($base.rebased|not) and $base.index==$i and
       ($base|{index,job_period_index,eligible,incoming_cursor,lookup_cursor,
               inherited_source,inherited_token,requested_source})==
       ($candidate|{index,job_period_index,eligible,incoming_cursor,lookup_cursor,
                    inherited_source,inherited_token,requested_source}) and
       ($a.steps[$i]|del(.raw[21:23],.source,.emitted))==
       ($b.steps[$i]|del(.raw[21:23],.source,.emitted));
       "rebase changed the pre-decision history or native proposal \($name)")
  end;

def audit_arm($d;$old;$inherited;$rebase;$name):
  require(($inherited|prior_arm)==$old; "inherited writer differs from selective predecessor \($name)") |
  retry_projection($inherited;$name) | retry_projection($rebase;$name) |
  reduce range(0;($inherited.passes|length)) as $i (.; audit_pass($d;$inherited.passes[$i];"inherited";"\($name)/inherited/\($i)")) |
  reduce range(0;($rebase.passes|length)) as $i (.;
    audit_pass($d;$rebase.passes[$i];"rebase";"\($name)/rebase/\($i)") |
    if $inherited.passes[$i]!=null then
      compare_pass($inherited.passes[$i];$rebase.passes[$i];"\($name)/\($i)")
    else . end) |
  require(($inherited.passes|length)==($rebase.passes|length) or $rebase.passes[0].home_entry.rebased;
      "retry changed before the source intervention \($name)") |
  {inherited:{reply:$inherited.reply,passes:[$inherited.passes[]|
     {discarded,empty_read,terminal,home_entry,home_gate,suffix:suffix(.;.home_entry)}]},
   rebase:{reply:$rebase.reply,passes:[$rebase.passes[]|
     {discarded,empty_read,terminal,home_entry,home_gate,suffix:suffix(.;.home_entry)}]}};

only_document("dispatch";$dispatch) as $d |
only_document("prior";$prior) as $old |
only_document("inherited";$inherited) as $a |
only_document("rebase";$rebase) as $b |
([$d.rows[].id]|sort) as $ids |
require(($d|keys)==["home_form","job_form","rows"] and $d.job_form==1223 and $d.home_form==1553
    and $ids==($ids|unique) and $ids==([$old[].id]|sort) and
    $ids==([$a[].id]|sort) and $ids==([$b[].id]|sort); "writer identities differ") |
(INDEX($old[];.id)) as $o | (INDEX($a[];.id)) as $a | (INDEX($b[];.id)) as $b |
[$d.rows[] as $r | $o[$r.id] as $old | $a[$r.id] as $a | $b[$r.id] as $b |
  require(($r|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
     $r.role=="job" and all($r.prompt[];is_u32) and
     ($r.job_entry_start|is_u32) and $r.job_entry_start<($r.prompt|length) and
     ($r.home_entry_start|is_u32) and $r.home_entry_start<($r.prompt|length) and
     $r.prompt==$old.prompt and $r.prompt==$a.prompt and $r.prompt==$b.prompt;
     "writer prompt or dispatch fields differ \($r.id)") |
  {id:$r.id, arms:(reduce states[] as $state ({}; .[$state]=
    audit_arm($r;$old[$state];$a[$state];$b[$state];"\($r.id)/\($state)")))}] |
{reached:length,rows:.}
