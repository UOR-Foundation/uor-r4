def need($condition;$message):
  if $condition then . else error($message) end;
def state:
  if .==null then null else {form,entry,source,token:.emitted} end;
def raw_without_event:
  del(.baseline.passes[].role_handoff.pending_action.home_live);
def pending: .role_handoff.pending_action;
def event: pending.home_live;

def wrong_at($pass;$w;$physical):
  ([$pass.reply|length,$w.gold|length]|max) as $end |
  first(range(0;$end) as $i |
    $pass.steps[$i] as $step |
    select($pass.reply[$i]!=$w.gold[$i] or
      ($physical and $w.copy_sources[$i]!=null and $step.source!=$w.copy_sources[$i])) |
    {index:$i,expected:$w.gold[$i],actual:$pass.reply[$i],
     expected_source:$w.copy_sources[$i],actual_source:$step.source}) // null;

def adjacent_period($pass;$w;$e):
  $pass.steps[$e.opener_index-1] as $step |
  $step.emitted==16 and
  ([$w.sources.job[1],$w.sources.home[1]]|index($step.source))!=null and
  $e.prior_period=={index:$step.index,source:$step.source};

def physical_event($pass;$w;$arm):
  ($pass|event) as $e |
  if $e==null then null
  else
    $pass.steps[$e.opener_index] as $opener |
    $pass.steps[$e.index] as $next |
    ($pass|pending) as $pending |
    need($e.mode==$arm and $e.index==$e.opener_index+1 and $e.opener_index>=1 and
      [$e.opener_token,$e.opener_source,$e.opener_form]==[$opener.emitted,$opener.source,$opener.form] and
      [$opener.emitted,$opener.form]==[617,1553] and
      adjacent_period($pass;$w;$e) and
      $e.assistant_turn==$w.assistant and $e.current_user==$w.current_user and
      $e.final==($next|state);
      "bad late HOME opener, original period or emitted event receipt for "+$w.id) |
    need((if $e.boundary=="pair_release" then
         $pending.release_successor.index==$e.opener_index and
         $pending.release_successor.second_period==$e.prior_period and
         $pending.release_successor.final==($opener|state)
       elif $e.boundary=="repeated_job_release" then
         $e.prior_period.source==$w.sources.job[1] and
         ($pending.repeated_period==null or $pending.repeated_period==$e.prior_period) and
         ($pending.terminal==null or $pending.terminal.state=="home") and
         $pending.opportunity.index!=null
       else false end); "late HOME boundary has no original predecessor for "+$w.id) |
    need(
      (if $e.status=="assistant_unavailable" then
         $e.assistant_opener_source==null and $e.expected_source==null and
         $e.proposed_source==null and $e.applied==false and $e.final==$e.native
       else
         $e.assistant_opener_source==$w.auth_address-1 and
         $e.expected_source==$w.auth_address and $e.expected_token==$w.prompt[$w.auth_address] and
         ([617,2097,315]==$w.prompt[$e.expected_source-1:$e.expected_source+2]) and
         (if $arm=="auth" then
            [$e.proposed_source,$e.proposed_token]==[$w.auth_address,2097] and $e.same_token==true and
            (if $e.status=="native_eos" then
               $e.native.token==1 and $e.applied==false and $e.final==$e.native
             elif $e.status=="source_unverified" then $e.applied==false and $e.final==$e.native
             else
               $e.status=="authenticated" and $e.applied==true and
               [$e.final.source,$e.final.token]==[$w.auth_address,2097] and
               $next.action=="assistant_next" and $next.attempt_source==$w.auth_address and
               $next.raw[21:23]==[$w.auth_address,2097]
             end)
          else
            $e.status=="wrong_address" and $e.applied==false and $e.same_token==true and
            $e.final==$e.native and $e.proposed_source==$w.rival_addresses[-1] and
            $e.proposed_source!=$e.expected_source and $e.proposed_token==2097 and
            $w.prompt[$e.proposed_source]==2097
          end)
       end);
      "assistant source, same-token rival, authenticator or preserved EOS disagrees for "+$w.id) |
    $e
  end;

def home_progress($pass;$w):
  $w.home_offset as $o |
  if $o==null then null
  else
    $w.sources.home as [$start,$period] |
    $pass.steps as $s |
    ($s[$o].emitted==617 and
      $pass.reply[:$o]==$w.gold[:$o] and
      all(range(0;$o); $w.copy_sources[.] as $src | $src==null or $s[.].source==$src)) as $you |
    ($you and $s[$o+1].emitted==2097) as $live |
    ($live and $s[$o+2].emitted==315) as $in |
    ($in and $s[$o+3].emitted==$w.prompt[$start]) as $surface_value |
    ($surface_value and $s[$o+3].source==$start) as $value |
    ($o+3+$period-$start) as $finish |
    ($in and $pass.reply[$o+3:$finish+1]==$w.prompt[$start:$period+1]) as $surface_period |
    ($surface_period and ($s[$o+3:$finish+1]|map(.source))==[range($start;$period+1)]) as $physical_period |
    {you:$you,live:$live,in:$in,surface_value_start:$surface_value,physical_value_start:$value,
     surface_period:$surface_period,physical_period:$physical_period,
     eos_after_physical_period:($physical_period and $s[$finish+1].emitted==1 and $pass.terminal=="eos"),
     next: ($s[$o+1:$o+4]|map({index,emitted,source,form,action})),
     after_period:($s[$finish+1]| if .==null then null else {index,emitted,source,form,action} end)}
  end;

def attempt($w;$arm;$i):
  . as $pass |
  need(.retry_policy=="selective" and (.steps|map(.index))==[range(0;(.reply|length))] and
       .reply==(.steps|map(.emitted)) and
       (if .terminal=="eos" then .reply[-1]==1 and all(.reply[:-1][];.!=1)
        elif .terminal=="exhausted" then .exhaustion.index==(.reply|length) and all(.reply[];.!=1)
        elif .terminal=="cap" then (.reply|length)==48 and all(.reply[];.!=1)
        else false end);
       "reply, EOS, cap, exhaustion or retry policy is malformed for "+$w.id) |
  wrong_at($pass;$w;false) as $literal |
  wrong_at($pass;$w;true) as $physical |
  physical_event($pass;$w;$arm) as $event |
  {attempt:$i,discarded,terminal,literal_first_wrong:$literal,physical_first_wrong:$physical,
   literal_exact:($literal==null and .terminal=="eos"),physical_exact:($physical==null and .terminal=="eos"),
   event:$event,home:home_progress($pass;$w)};

def comparison($baseline;$auth;$w):
  ($auth|event) as $e |
  if $e==null or $e.applied==false then
    need(($baseline|del(.role_handoff.pending_action.home_live))==
         ($auth|del(.role_handoff.pending_action.home_live));
         "changed trace without authenticated read for "+$w.id)
  else
    ($baseline|pending) as $bp | ($auth|pending) as $ap |
    need($baseline.steps[:$e.index]==$auth.steps[:$e.index] and
       $e.native==($baseline.steps[$e.index]|state) and
       ($bp|{bit,inference,mode,opening,opportunity,reader_inference,release_successor,repeated_period})==
       ($ap|{bit,inference,mode,opening,opportunity,reader_inference,release_successor,repeated_period}) and
       ($baseline|{retry_policy,form_order,first_role})==($auth|{retry_policy,form_order,first_role});
       "inherited history, prefix, action, release or retry diverged before intervention for "+$w.id)
  end;

def index_arm: .[0] | INDEX(.id);
($prior|index_arm) as $p | ($baseline|index_arm) as $b | ($auth|index_arm) as $a | ($wrong|index_arm) as $x |
(map(.id)|sort) as $ids |
need(all([$p,$b,$a,$x][];keys==$ids); "raw arm census mismatch") |
[.[] as $w |
  $w.id as $id |
  need($p[$id]==$b[$id] and ($x[$id]|raw_without_event)==$b[$id] and
    all([$b[$id],$a[$id],$x[$id]][];keys==["baseline","id","prompt"] and .prompt==$w.prompt and
      (.baseline|(.passes|length)==(if .empty_read_retry then 2 else 1 end) and
        (.passes|map(.discarded))==(if .empty_read_retry then [true,false] else [false] end) and
        [.reply,.steps]==[.passes[-1].reply,.passes[-1].steps]));
    "wrong arm changed frozen trace, or raw retry, prompt or row mismatch for "+$id) |
  ($b[$id].baseline.passes) as $bp | ($a[$id].baseline.passes) as $ap |
  ($x[$id].baseline.passes) as $xp |
  need(all($bp[];event==null) and
    ($b[$id].baseline.form_route==$a[$id].baseline.form_route) and
    ($ap|length)>0; "new receipt in baseline or changed initial form route for "+$id) |
  [range(0;([$bp|length,$ap|length]|min)) as $i |
    comparison($bp[$i];$ap[$i];$w) |
    need(($ap[$i]|event|[.status,.index,.native]) as $got |
         ($xp[$i]|event|[.status,.index,.native]) as $control |
         ($got[1:]==$control[1:]) and
         (if (["authenticated","native_eos","source_unverified"]|index($got[0]))!=null
           then $control[0]=="wrong_address" else $got[0]==$control[0] end);
         "auth and same-token rival did not attempt the same reached opportunity for "+$id)] |
  need(($ap|length)==($bp|length) or any($ap[];event.applied==true);
    "retry changed without accepted read for "+$id) |
  {id:$id,terminal:$w.terminal,order:$w.order,repeat_job:$w.repeat_job,carrier:$w.carrier,placement:$w.placement,
   home_offset:$w.home_offset,
   terminal_pair:$w.terminal_pair,order_pair:$w.order_pair,ordinary_exact:$w.ordinary_exact,
   rows:({baseline:$bp,auth:$ap,wrong:$xp}|to_entries|map(
      .key as $arm | .value as $passes |
      {key:$arm,value:[range(0;($passes|length)) as $i | $passes[$i]|attempt($w;$arm;$i)]}
     )|from_entries)}
]
