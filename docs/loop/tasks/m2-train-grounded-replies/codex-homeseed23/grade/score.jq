def need($ok;$message):
  if $ok then . else error($message) end;
def absent_word: . // 4294967295;
def integer: type=="number" and .>=0 and .==floor;
def pos($p;$a): if $a==null then null elif $a|integer and .<($p|length) then $p[$a] else null end;
def step_state:
  if .==null then null else {form,entry,source,token:.emitted} end;

def first_wrong($reply;$steps;$gold;$sources;$physical):
  first(range(0;([$reply,$gold]|map(length)|max)) as $index |
    $sources[$index] as $expected_source |
    $steps[$index].source as $actual_source |
    select($reply[$index]!=$gold[$index] or
      ($physical and $expected_source!=null and $expected_source!=$actual_source)) |
    {index:$index,expected_token:$gold[$index],actual_token:$reply[$index],
     expected_source:$expected_source,actual_source:$actual_source}) // null;

def score_attempt($w;$selected):
  . as $attempt |
  $w.id as $id |
  need(.retry_policy=="selective"
    and (.reply|type)=="array" and (.steps|type)=="array"
    and .reply==(.steps|map(.emitted))
    and (.steps|map(.index))==[range(0;(.reply|length))]
    and (if .terminal=="eos" then .reply[-1]==1 and all(.reply[:-1][]; .!=1)
      elif .terminal=="exhausted" then .exhaustion.index==(.reply|length) and all(.reply[]; .!=1)
      elif .terminal=="cap" then (.reply|length)==48 and all(.reply[]; .!=1)
      else false end); "invalid emitted EOS, cap, exhaustion or retry mode at "+$id) |
  need(all(.steps[]; . as $step |
    ($w.prompt+$attempt.reply[:$step.index]) as $available |
    (.emitted|integer and .<4096) and
    (.raw|type)=="array" and (.raw|length)==23 and
    .raw[21:23]==[(.source|absent_word),.emitted] and .raw[14]==(.cursor|absent_word) and
    (.index==0 or .incoming_cursor==$attempt.steps[.index-1].source) and
    (.index!=0 or .incoming_cursor==null) and
    (.source==null or pos($available;.source)==.emitted))
    and (.exhaustion==null or .exhaustion.incoming_cursor==.steps[-1].source);
    "invalid token, physical read address or carried cursor at "+$id) |
  .role_handoff.pending_action.home_value as $value |
  .role_handoff.pending_action.home_live as $live |
  need(($live==null or (
    $live.assistant_turn==$w.assistant and $live.current_user==$w.current_user and
    $live.final==($attempt.steps[$live.index]|step_state) and
    (if $live.applied then
      $attempt.steps[$live.index].source==$w.assistant_live and
      $attempt.steps[$live.index].emitted==2097
     else true end))) and
    ($value==null or (
      $value.live_index==$live.index and $live.applied and
      $value.live_source==$w.assistant_live and
      $value.in_index==$value.live_index+1 and $value.index==$value.in_index+1 and
      $attempt.steps[$value.in_index].emitted==315 and
      $value.in_source==$attempt.steps[$value.in_index].source and
      $value.expected_source==$selected and
      $value.expected_token==pos($w.prompt;$value.expected_source) and
      $value.proposed_token==pos($w.prompt;$value.proposed_source) and
      $value.job_token==pos($w.prompt;$value.job_source) and
      $value.final==($attempt.steps[$value.index]|step_state) and
      (if $value.applied then $value.status=="authenticated"
        and $attempt.steps[$value.index].action=="home_value_entry"
        and $attempt.steps[$value.index].source==$selected
       else true end)));
    "unbound assistant-live or home-value witness at "+$id) |
  (if $w.gold!=null then first_wrong(.reply;.steps;$w.gold;$w.copy_sources;false) else null end) as $literal |
  (if $w.gold!=null then first_wrong(.reply;.steps;$w.gold;$w.copy_sources;true) else null end) as $physical |
  {terminal,discarded,emitted_eos:(.reply[-1]==1),emitted_tokens:(.reply|length),
   literal_first_wrong:$literal,physical_first_wrong:$physical,
   literal_exact:(if $w.gold==null then null else $literal==null and .terminal=="eos" end),
   physical_exact:(if $w.gold==null then null else $physical==null and .terminal=="eos" end),
   home_value:$value,home_live_status:$live.status,home_gate:.fourth_home.gate,
   home_period:.fourth_home.span.period_source,home_eos_release:.fourth_home.eos_release.status};

def piece:
  if .==null then null elif .==1 then "<EOS>" else $pieces[0][.]|implode end;
def reply_text:
  [ .[] | piece ] | join("");
def decoded:
  if .==null then null else .+{expected_piece:(.expected_token|piece),actual_piece:(.actual_token|piece)} end;
def original_wrong($w;$a):
  first(range(0;($w.copy_sources|length)) as $i |
    select($w.copy_sources[$i]!=null and $w.copy_sources[$i]!=$a.steps[$i].source) |
    {index:$i,expected_source:$w.copy_sources[$i],actual_source:$a.steps[$i].source,
     expected_token:$w.gold[$i],actual_token:$a.reply[$i]}) // null;
def rival_offer($w;$winner):
  $w.prompt[$w.home.value_start] as $token |
  [range($w.home.value_end+1;$w.current_user[1]) | select($w.prompt[.]==$token)] as $matches |
  if $winner!=null and ($matches|index($winner))!=null then $winner
  elif ($matches|length)==1 then $matches[0] else null end;
def score($w;$arm):
  . as $a | .home_handoff.event as $e |
  .steps[$e.index // 0] as $step |
  ($e.seed // null) as $seed |
  need($e==null or ($e.expected_source==$w.home.value_start and $e.index>=0 and
    $e.realized_source==$step.source and
    ($e.winning_copy_source==null or pos($w.prompt+$a.reply[:$e.index];$e.winning_copy_source)==$e.token) and
    ($e.status!="latched" or $step.source==$w.home.value_start));"inconsistent native handoff at "+$w.id) |
  need(if $arm=="native" or $e==null then $seed==null
    else $seed!=null and
    $seed.mode==(if $arm=="verified" then "seed" else "rival" end) and
    [$seed.value_start,$seed.value_end,$seed.turn_end]==[$w.home.value_start,$w.home.value_end,$w.current_user[1]] and
    $seed.proposed_token==pos($w.prompt;$seed.proposed_source) and
    $step.proposal_raw[21:23]==[($seed.native_source|absent_word),$seed.native_token] and
    $e.token==$seed.native_token and
    $seed.proposed_source==(if $arm=="verified" then $w.home.value_start else rival_offer($w;$e.winning_copy_source) end) and
    (if $seed.status=="latched" then $seed.proposed_source==$w.home.value_start and
       $step.source==$seed.proposed_source and $step.emitted==$seed.proposed_token and $e.status=="latched"
     elif $seed.status=="wrong_address" then $seed.proposed_source!=null and $seed.proposed_source!=$w.home.value_start
     else ($seed.status|IN("rival_unavailable","source_unverified","native_proposal_not_realized")) end)
    end;"unbound intervention receipt at "+$w.id) |
  score_attempt($w;$w.home.value_start) |
  {terminal,discarded,emitted_eos,emitted_tokens,literal_exact,physical_exact,decoded_reply:($a.reply|reply_text),
   literal_first_wrong:(.literal_first_wrong|decoded),physical_first_wrong:(.physical_first_wrong|decoded),
   source_first_wrong:(original_wrong($w;$a)|decoded),
   handoff:(if $e==null then null else $e|{index,status,winning_copy_source,token,realized_source,seed,
     step_action:$step.action,next_incoming_cursor:$a.steps[$e.index+1].incoming_cursor} end)};
def scored_row($w;$arm):
  . as $r | .home_locator as $loc | .baseline as $b |
  need((keys==["baseline","home_locator","id","prompt"]) and .id==$w.id and .prompt==$w.prompt and
    (if $loc.status=="accepted" then
      [$loc.current_user,$loc.admitted_start,$loc.proposed_start,$loc.candidate,$loc.same_token,$loc.source_verified,$loc.candidate_count,
       $loc.proposed_token,$loc.candidate_token]==
      [$w.current_user,$w.home.value_start,$w.home.value_start,$w.home,true,true,1,$w.prompt[$w.home.value_start],$w.prompt[$w.home.value_start]]
    else $loc.admitted_start==null and $loc.source_verified==false end) and
    (if $loc.admitted_start==null then $b=={reply:[],steps:[],passes:[],empty_read_retry:null}
     else ($b.empty_read_retry|type)=="boolean" and [$b.reply,$b.steps]==[$b.passes[-1].reply,$b.passes[-1].steps] and
       ($b.passes|map(.discarded))==(if $b.empty_read_retry then [true,false] else [false] end) end);
    "raw input, read interval or returned attempt mismatch at "+$w.id) |
  {id:$w.id,condition:$w.condition,pair:$w.pair,fact:$w.fact,terminal:$w.terminal,competitor:$w.competitor,
   assertion:$w.assertion,owed:$w.owed,home:$w.home,foil:$w.foil,job:$w.job,locator:$loc,
   home_text:($w.prompt[$w.home.value_start:$w.home.value_end]|reply_text),
   foil_text:(if $w.foil!=null then $w.prompt[$w.foil.value_start:$w.foil.value_end]|reply_text else null end),
   expected_reply:($w.gold|reply_text),
   retry:$b.empty_read_retry,attempts:[$b.passes[]|score($w;$arm)]};
($raw[0]|INDEX(.id)) as $raw_by_id |
need((map(.id)|sort)==($raw[0]|map(.id)|sort) and (map(.id)|unique|length)==length;
  "raw arm ID census disagrees with packet") |
[.[] as $w | $raw_by_id[$w.id]|scored_row($w;$arm)]
