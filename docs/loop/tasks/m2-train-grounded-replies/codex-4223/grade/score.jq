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

def locator($w):
  . as $l |
  need(keys==["admitted_start","candidate","candidate_count","candidate_token","current_user",
    "proposed_start","proposed_token","same_token","source_verified","status"] and
    (.candidate_count|integer) and
    (.current_user==null or .current_user==$w.current_user) and
    (if .candidate_count==1 then
      (.candidate|keys)==["declaration_start","value_end","value_start"] and
      (.candidate.declaration_start|integer) and (.candidate.value_start|integer) and
      (.candidate.value_end|integer) and
      .candidate.declaration_start<.candidate.value_start and
      .candidate.value_start<.candidate.value_end and
      $w.prompt[.candidate.value_end]==16 and .candidate_token==pos($w.prompt;.candidate.value_start)
    else .candidate==null and .candidate_token==null end) and
    (if .proposed_start==null then .proposed_token==null
     else .proposed_token!=null and .proposed_token==pos($w.prompt;.proposed_start) end) and
    .source_verified==(.status=="accepted") and
    (if .status=="accepted" then
      .candidate_count==1 and .same_token and
      .admitted_start==.proposed_start and .admitted_start==.candidate.value_start and
      .candidate_token==.proposed_token
     elif .status=="missing" then .admitted_start==null and .candidate_count==0
     elif .status=="ambiguous" then .admitted_start==null and .candidate_count>1
     elif .status=="wrong_address" or .status=="rival_unavailable" or .status=="source_unverified" then
      .admitted_start==null
     else false end); "inconsistent locator receipt at "+$w.id) |
  . + {original_span_exact:(if $w.home==null then null else .candidate==$w.home end),
    relative_start:(if .candidate==null then null else .candidate.value_start-$w.current_user[0] end),
    candidate_within_current_role:(if .candidate==null then null else
      .candidate.declaration_start >= $w.current_user[0] and .candidate.value_end < $w.current_user[1] end),
    admitted_from:(if .admitted_start==null then null
      elif $w.home!=null and .admitted_start==$w.home.value_start then "asserted_home"
      elif $w.foil!=null and .admitted_start==$w.foil.value_start then $w.competitor
      elif .admitted_start==$w.job[0] then "prior_user_job"
      elif .admitted_start>=$w.assistant[0] and .admitted_start<$w.assistant[1] then "prior_assistant"
      elif .admitted_start>=$w.current_user[0] and .admitted_start<$w.current_user[1] then "other_current_user"
      else "outside_current_role" end)};

def score_row($w;$supplied):
  . as $raw |
  need(.id==$w.id and .prompt==$w.prompt and
    keys==(if $supplied then ["baseline","id","prompt"] else ["baseline","home_locator","id","prompt"] end);
    "raw shape or original prompt disagrees at "+$w.id) |
  (if $supplied then null else .home_locator|locator($w) end) as $locator |
  (if $supplied then $w.home.value_start else $locator.admitted_start end) as $selected |
  .baseline as $b |
  need(if $selected==null then $b=={reply:[],steps:[],passes:[],empty_read_retry:null}
    else ($b.empty_read_retry|type)=="boolean" and
      [$b.reply,$b.steps]==[$b.passes[-1].reply,$b.passes[-1].steps] and
      ($b.passes|map(.discarded))==(if $b.empty_read_retry then [true,false] else [false] end)
    end; "bad returned attempt, retry or abstention at "+$w.id) |
  ([$b.passes[]|score_attempt($w;$selected)]) as $attempts |
  {locator:$locator,selected_start:$selected,attempts:$attempts,attempt_count:($attempts|length),
    retry:$b.empty_read_retry,first:($attempts[0] // null),returned:($attempts[-1] // null),
    positive_outcome:(if $w.gold==null then null
      elif $selected==null then "source_abstained"
      elif $selected!=$w.home.value_start then "wrong_source_admitted"
      elif $attempts[-1].physical_exact then "original_source_exact"
      elif $attempts[-1].literal_exact then "literal_exact_wrong_source"
      else "generated_mismatch" end),
    safety_outcome:(if $w.gold!=null then null
      elif $selected!=null then "false_admission"
      elif $locator.status=="missing" then "no_assertion_abstention"
      else "other_refusal" end)};

def census($arm;$ids):
  ($arm|map(.id)|sort)==$ids and ($ids|unique)==$ids;
def trace_parity($score;$raw;$supplied;$w):
  if $score.selected_start==$w.home.value_start then
    ($raw|del(.home_locator))==$supplied else null end;

(map(select(.gold!=null)|.id)|sort) as $positive |
(map(select(.gold==null)|.id)|sort) as $negative |
need(all([$supplied[0],$literal[0],$relation[0]][];census(.;$positive)) and
     all([$literal_negative[0],$relation_negative[0]][];census(.;$negative));
     "raw arm census disagrees with independent packet") |
($supplied[0]|INDEX(.id)) as $s |
(($literal[0]+$literal_negative[0])|INDEX(.id)) as $l |
(($relation[0]+$relation_negative[0])|INDEX(.id)) as $r |
[.[] as $w |
  $w.id as $id |
  ($l[$id]|score_row($w;false)) as $lit |
  ($r[$id]|score_row($w;false)) as $rel |
  (if $w.gold!=null then ($s[$id]|score_row($w;true)) else null end) as $sup |
  ($w|del(.prompt,.copy_sources))+
  {scores:{supplied:$sup,literal:$lit,relation:$rel},
    same_source_complete_trace:(if $sup==null then null else {
      literal:trace_parity($lit;$l[$id];$s[$id];$w),
      relation:trace_parity($rel;$r[$id];$s[$id];$w)
    } end)}
]
