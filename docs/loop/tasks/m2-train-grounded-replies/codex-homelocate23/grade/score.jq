def need($condition;$message):
  if $condition then . else error($message) end;
def state:
  if .==null then null else {form,entry,source,token:.emitted} end;
def pending: .role_handoff.pending_action;
def live: pending.home_live;
def event: pending.home_value;
def without_value: del(.role_handoff.pending_action.home_value);
def word: if .==null then 4294967295 else . end;
def render_step:
  if .==null then null else
    {index,emitted,source,form,entry,action,attempt_source,cursor,incoming_cursor,lookup_cursor,
     active_before,active_after,release_armed,release_pending,release_consumed,kind,raw,proposal_raw}
  end;

def wrong_at($pass;$w;$physical):
  ([$pass.reply|length,$w.gold|length]|max) as $end |
  first(range(0;$end) as $i |
    $pass.steps[$i] as $step |
    select($pass.reply[$i]!=$w.gold[$i] or
      ($physical and $w.copy_sources[$i]!=null and $step.source!=$w.copy_sources[$i])) |
    {index:$i,expected:$w.gold[$i],actual:$pass.reply[$i],
     expected_source:$w.copy_sources[$i],actual_source:$step.source}) // null;

def candidate_at($pass;$i):
  if $pass.steps[$i]!=null then
    {state:"emitted",step:($pass.steps[$i]|render_step)}
  elif $pass.exhaustion.index==$i then {state:"exhausted",decision:$pass.exhaustion}
  elif $i==($pass.reply|length) then {state:$pass.terminal}
  else {state:"unreached"} end;

def verify_live($pass;$w):
  ($pass|live) as $l |
  if $l==null then .
  else
    $pass.steps[$l.index-1] as $you |
    $pass.steps[$l.index-2] as $period |
    ($pass|pending) as $pending |
    need($l.mode=="auth" and $l.index==$l.opener_index+1 and $l.opener_index>=1 and
      [$l.opener_token,$l.opener_source,$l.opener_form]==[$you.emitted,$you.source,$you.form] and
      [$you.emitted,$you.form]==[617,1553] and
      $period.emitted==16 and $l.prior_period=={index:$period.index,source:$period.source} and
      (([$w.sources.job[1],$w.sources.home[1]]|index($period.source))!=null) and
      $l.assistant_turn==$w.assistant and $l.current_user==$w.current_user and
      $l.final==($pass.steps[$l.index]|state) and
      (if $l.applied then
        $l.status=="authenticated" and
        [$l.assistant_opener_source,$l.expected_source,$l.proposed_source]==
          [$w.auth_address-1,$w.auth_address,$w.auth_address] and
        [$l.expected_token,$l.proposed_token,$l.final.token,$l.final.source]==
          [2097,2097,2097,$w.auth_address] and
        $pass.steps[$l.index].action=="assistant_next" and
        $pass.steps[$l.index].raw[21:23]==[$w.auth_address,2097]
      else $l.final==$l.native end);
      "inherited assistant-live provenance disagrees for "+$w.id) |
    need((if $l.boundary=="pair_release" then
         $pending.release_successor.index==$l.opener_index and
         $pending.release_successor.second_period==$l.prior_period and
         $pending.release_successor.final==($you|state)
       elif $l.boundary=="repeated_job_release" then
         $l.prior_period.source==$w.sources.job[1] and
         ($pending.repeated_period==null or $pending.repeated_period==$l.prior_period) and
         ($pending.terminal==null or $pending.terminal.state=="home") and
         $pending.opportunity.index!=null
       else false end); "inherited post-period home handoff disagrees for "+$w.id)
  end;

def verify_value($pass;$w;$arm):
  ($pass|event) as $e |
  if $e==null then null
  else
    ($pass|live) as $l |
    $pass.steps[$e.live_index] as $live_step |
    $pass.steps[$e.in_index] as $in |
    $pass.steps[$e.index] as $step |
    $w.sources.home[0] as $home |
    $w.sources.job[0] as $job |
    ($pass.steps[$e.index+1] // (if $pass.exhaustion.index==$e.index+1 then $pass.exhaustion else null end)) as $following |
    need(
      $arm!="baseline" and $e.mode==$arm and
      $l.applied and $l.index==$e.live_index and $e.live_index+1==$e.in_index and
      $e.in_index+1==$e.index and
      [$live_step.emitted,$live_step.source,$e.live_source]==[2097,$w.auth_address,$w.auth_address] and
      $in.emitted==315 and $in.stock_token==315 and $e.in_source==$in.source and
      $in.incoming_cursor==$w.auth_address and $in.lookup_cursor==$w.auth_address and
      $e.final==($step|state) and
      $e.incoming_cursor==($step // $pass.exhaustion).incoming_cursor and
      $e.lookup_cursor==($step // $pass.exhaustion).lookup_cursor and
      ($step==null or $e.old_active_cursor==$step.active_before) and
      $e.downstream_cursor==$following.incoming_cursor;
      "value-entry history, following in or cursor receipt disagrees for "+$w.id) |
    need(
      $home!=$job and $home>=$w.current_user[0] and $home<$w.current_user[1] and
      $job<$w.assistant[0] and $w.prompt[$home]==$w.prompt[$job] and
      (if $e.status=="source_unverified" or $e.status=="rival_unavailable" or $e.status=="competing_cursor" then
         $e.applied==false
       else
         [$e.expected_source,$e.expected_token,$e.job_source,$e.job_token]==
           [$home,$w.prompt[$home],$job,$w.prompt[$job]] and
         (if $arm=="wrong" then
            $e.status=="wrong_address" and $e.applied==false and $e.same_token==true and
            [$e.proposed_source,$e.proposed_token]==[$job,$w.prompt[$job]]
          else
            [$e.proposed_source,$e.proposed_token]==[$home,$w.prompt[$home]] and $e.same_token==true and
            (if $e.status=="native_eos" then $e.applied==false and $e.final.token==1
             elif $e.status=="native_ready" then $e.applied==false and
                [$e.final.source,$e.final.token]==[$home,$w.prompt[$home]]
             else $e.status=="authenticated" and $e.applied==true and
                [$e.final.source,$e.final.token]==[$home,$w.prompt[$home]] and
                $step.action=="home_value_entry" and $step.kind==10 and
                $step.raw[21:23]==[$home,$w.prompt[$home]] and
                ($pass.fourth_home.span.events[0] |
                  .copy_action=="native_entry" and .matched and .source_matches and
                  [.index,.expected_source,.actual_source,.expected_token,.actual_token]==
                    [$e.index,$home,$home,$w.prompt[$home],$w.prompt[$home]])
             end)
          end)
       end);
      "original home, original-job equal-token foil or entry authentication disagrees for "+$w.id) |
    $e
  end;

def copy_observation($pass;$w;$start):
  $w.sources.home as [$home,$period] |
  ($start+$period-$home) as $finish |
  [range($start;$finish+1) as $i |
    ($home+$i-$start) as $source |
    {index:$i,expected_source:$source,expected_token:$w.prompt[$source],
     actual:candidate_at($pass;$i)}] as $tokens |
  ($tokens|all(.[]; .actual.step.emitted==.expected_token)) as $surface |
  ($surface and ($tokens|all(.[]; .actual.step.source==.expected_source))) as $physical |
  ($physical and ($tokens[1:]|all(.[]; . as $token |
    .actual.step.incoming_cursor==(.expected_source-1) and
    .actual.step.lookup_cursor==(.expected_source-1) and
    .actual.step.cursor==(.expected_source-1) and
    .actual.step.raw[14]==(.expected_source-1) and
    .actual.step.raw[21:23]==[$token.expected_source,$token.expected_token]))) as $cursor |
  ($pass.fourth_home.span | select(.events[0].index==$start) //
    null) as $span |
  ($pass.fourth_home.eos_release | select(.index==$finish+1) // null) as $release |
  (candidate_at($pass;$finish+1)) as $after |
  (if $span==null then null else
    ($span|{start,turn_end,stop,period_index,period_source,release_index,
      release_pending_at_end,events}) end) as $span_evidence |
  (if $release==null then null else $release |
    {index,status,overlay_won,actual_token,actual_source,
     lookup:(.lookup|{incoming_cursor,lookup_cursor,outcome,state,winner})} end) as $release_evidence |
  {value_steps:$tokens,surface_period:$surface,physical_period:$physical,cursor_through_period:$cursor,
   span:$span_evidence,release:$release_evidence,after_period:$after,
   existing_release_observed:($physical and $span.period_index==$finish and
     $span.period_source==$period and $span.release_index==$finish+1 and
     $release!=null and $release.lookup.incoming_cursor==$period and
     $release.actual_token==$after.step.emitted and $release.actual_source==$after.step.source),
   eos_after_physical_period:($physical and $pass.steps[$finish+1].emitted==1 and $pass.terminal=="eos")};

def home_progress($pass;$w):
  $w.home_offset as $o |
  if $o==null then null
  else
    $w.sources.home[0] as $start |
    $pass.steps as $s |
    ($s[$o].emitted==617 and
      $pass.reply[:$o]==$w.gold[:$o] and
      all(range(0;$o); $w.copy_sources[.] as $src | $src==null or $s[.].source==$src)) as $you |
    ($you and $s[$o+1].emitted==2097) as $live |
    ($live and $s[$o+2].emitted==315) as $in |
    ($in and $s[$o+3].emitted==$w.prompt[$start]) as $surface_value |
    ($surface_value and $s[$o+3].source==$start) as $value |
    (copy_observation($pass;$w;$o+3)) as $copy |
    {you:$you,live:$live,in:$in,surface_value_start:$surface_value,physical_value_start:$value,
     surface_period:($in and $copy.surface_period),physical_period:($in and $copy.physical_period),
     cursor_through_period:($in and $copy.cursor_through_period),
     eos_after_physical_period:($in and $copy.eos_after_physical_period),
     next: ($s[$o+1:$o+4]|map(render_step)),
     value_steps:$copy.value_steps,span:$copy.span,release:$copy.release,
     existing_release_observed:($in and $copy.existing_release_observed),after_period:$copy.after_period}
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
  need(all(.steps[]; (.raw|length)==23 and .raw[21:23]==[(.source|word),.emitted]);
       "raw address or token word disagrees for "+$w.id) |
  need(all(range(0;(.steps|length)) as $i | .steps[$i];
        .incoming_cursor==(if .index==0 then null else $pass.steps[.index-1].source end) and
        .raw[14]==(.cursor|word)) and
       (.exhaustion==null or .exhaustion.incoming_cursor==.steps[-1].source);
       "raw cursor or persisted cursor disagrees for "+$w.id) |
  verify_live($pass;$w) |
  wrong_at($pass;$w;false) as $literal |
  wrong_at($pass;$w;true) as $physical |
  verify_value($pass;$w;$arm) as $event |
  {attempt:$i,discarded,terminal,exhaustion,literal_first_wrong:$literal,physical_first_wrong:$physical,
   literal_exact:($literal==null and .terminal=="eos"),physical_exact:($physical==null and .terminal=="eos"),
   event:$event,home:home_progress($pass;$w),
   event_copy:(if $event==null then null else copy_observation($pass;$w;$event.index) end)};

def comparison($baseline;$auth;$wrong;$w):
  ($auth|event) as $e |
  ($wrong|event) as $foil |
  need(
    (if $e==null then $foil==null else
      [$e.index,$e.live_index,$e.live_source,$e.in_index,$e.in_source,$e.expected_source,$e.expected_token,
       $e.old_active_cursor,$e.incoming_cursor,$e.lookup_cursor,$e.native]==
      [$foil.index,$foil.live_index,$foil.live_source,$foil.in_index,$foil.in_source,$foil.expected_source,$foil.expected_token,
       $foil.old_active_cursor,$foil.incoming_cursor,$foil.lookup_cursor,$foil.native] and
      (if $e.applied then $foil.status=="wrong_address" else true end)
     end);
    "auth and foil did not attempt the same physical lookup for "+$w.id) |
  if $e==null or $e.applied==false then
    need(($baseline|without_value)==($auth|without_value);
         "changed trace without authenticated home-value entry for "+$w.id)
  else
    ($baseline|pending) as $bp | ($auth|pending) as $ap |
    $baseline.steps[$e.index] as $native_step |
    need($baseline.steps[:$e.index]==$auth.steps[:$e.index] and
       (if $native_step==null then $e.native==null and $baseline.exhaustion.index==$e.index
        else ($e.native // {} | [.source,.token])==[$native_step.stock_source,$native_step.stock_token] end) and
       ($bp|{bit,inference,mode,opening,opportunity,reader_inference,release_successor,repeated_period,home_live})==
       ($ap|{bit,inference,mode,opening,opportunity,reader_inference,release_successor,repeated_period,home_live}) and
       ($baseline|{retry_policy,form_order,first_role})==($auth|{retry_policy,form_order,first_role});
       "inherited prefix, lookup, handoff, live or retry diverged before value entry for "+$w.id)
  end;

def row_execution($name;$w):
  . as $row |
  (if $name=="discovered" or $name=="job" then ["baseline","home_locator","id","prompt"]
   else ["baseline","id","prompt"] end) as $shape |
  need(keys==$shape and .prompt==$w.prompt;"unbound raw row for "+$name+" "+$w.id) |
  if .home_locator!=null and .home_locator.status!="accepted" then
    need(.baseline=={reply:[],steps:[],passes:[],empty_read_retry:null};
      "rejected locator emitted or invoked generation or retry for "+$w.id)
  else
    need(.baseline|(.empty_read_retry|type)=="boolean" and
      (.passes|length)==(if .empty_read_retry then 2 else 1 end) and
      (.passes|map(.discarded))==(if .empty_read_retry then [true,false] else [false] end) and
      [.reply,.steps]==[.passes[-1].reply,.passes[-1].steps];
      "raw passes, returned reply or selective retry differs for "+$w.id)
  end;
def locator($w;$arm):
  .home_locator as $l |
  $w.sources.home[0] as $home | $w.sources.job[0] as $job |
  need(($l|keys)==["admitted_start","candidate","candidate_count","candidate_token","current_user","proposed_start",
       "proposed_token","same_token","source_verified","status"] and
       $l.current_user==$w.current_user and
       $l.source_verified==($l.status=="accepted") and
       ($l.candidate_count|type)=="number" and $l.candidate_count>=0 and
       (if $l.candidate_count==1 then
          ($l.candidate|keys)==["declaration_start","value_end","value_start"] and
          $l.candidate.declaration_start >= $w.current_user[0] and
          $l.candidate.declaration_start < $l.candidate.value_start and
          $l.candidate.value_start < $l.candidate.value_end and
          $l.candidate.value_end < $w.current_user[1] and
          $l.candidate_token==$w.prompt[$l.candidate.value_start]
        else $l.candidate==null and $l.candidate_token==null end) and
       (if $l.proposed_start==null then $l.proposed_token==null
        else $l.proposed_token==$w.prompt[$l.proposed_start] end) and
       (if $l.status=="accepted" then
          $arm=="discovered" and $l.admitted_start==$l.candidate.value_start and $l.admitted_start==$l.proposed_start
        elif $l.status=="wrong_address" then
          $arm=="job" and $l.admitted_start==null and $l.proposed_start==$job and
          $l.same_token and $l.proposed_token==$l.candidate_token and $l.proposed_start!=$l.candidate.value_start
        elif $l.status=="missing" then $l.admitted_start==null and $l.candidate_count==0
        elif $l.status=="ambiguous" then $l.admitted_start==null and $l.candidate_count>1
        elif $l.status=="rival_unavailable" or $l.status=="source_unverified" then $l.admitted_start==null
        else false end);
       "inconsistent locator receipt or equal-token job control for "+$w.id) |
  $l+{original_exact:([$l.candidate.declaration_start,$l.candidate.value_start,$l.candidate.value_end]==
         [$w.home_declaration.marker_start,$home,$w.sources.home[1]]),
      absolute:$l.candidate.value_start,
      relative:(if $l.candidate==null then null else ($l.candidate.value_start-$w.current_user[0]) end),
      generated_attempts:(.baseline.passes|length),
      emitted_eos:(.baseline.reply[-1]==1)};

def index_arm: .[0] | INDEX(.id);
($prior|index_arm) as $p | ($supplied|index_arm) as $s | ($discovered|index_arm) as $d |
($job|index_arm) as $j | ($late|index_arm) as $l |
(map(.id)|sort) as $ids |
need(all([$prior,$supplied,$discovered,$job,$late][]; (.[0]|map(.id)|sort)==$ids); "raw arm census mismatch") |
[.[] as $w |
  $w.id as $id |
  need($p[$id]==$s[$id];"predecessor and rebuilt supplied control differ for "+$id) |
  {supplied:$s[$id],discovered:$d[$id],job:$j[$id],late:$l[$id]} as $raw |
  need(all($raw|to_entries[]; .key as $name | .value | row_execution($name;$w) | true);
    "raw row failed custody for "+$id) |
  ($raw.discovered|locator($w;"discovered")) as $located |
  ($raw.job|locator($w;"job")) as $foil |
  need([$located.current_user,$located.candidate_count,$located.candidate,$located.candidate_token]==
       [$foil.current_user,$foil.candidate_count,$foil.candidate,$foil.candidate_token];
       "discovery and admission foil did not resolve the same original input for "+$id) |
  (if $located.admitted_start==$w.sources.home[0] then
     ($raw.discovered|del(.home_locator))==$raw.supplied else null end) as $same_trace |
  ($raw|map_values(.baseline.passes)) as $passes |
  need($raw.supplied.baseline.form_route==$raw.late.baseline.form_route;
       "downstream foil changed initial form route for "+$id) |
  [range(0;([$passes.supplied|length,$passes.late|length]|min)) as $i |
    comparison(($passes.late[$i]|without_value);$passes.supplied[$i];$passes.late[$i];$w)] |
  need(($passes.supplied|length)==($passes.late|length) or any($passes.supplied[];event.applied==true);
    "late foil changed retries without an authenticated value decision for "+$id) |
  ($w | {id,terminal,order,repeat_job,carrier,placement,home_offset,terminal_pair,order_pair,
     home_placement,home_placement_pair,home_relative_start,sources,ordinary_exact}) +
  {locator:{discovered:$located,job:$foil},same_trace:$same_trace,
   rows:($passes|to_entries|map(
      .key as $arm | .value as $attempts |
      {key:$arm,value:[range(0;($attempts|length)) as $i |
         $attempts[$i]|attempt($w;(if $arm=="late" then "wrong" else "auth" end);$i)]}
     )|from_entries)}
]
