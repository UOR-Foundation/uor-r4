def event: .role_handoff.pending_action.home_live;
def without_event: del(.baseline.passes[].role_handoff.pending_action.home_live);
def require($f; $why): if $f then . else error($why) end;
def named($step):
  if $step == null then null
  else {form:$step.form,entry:$step.entry,token:$step.emitted,source:$step.source} end;
def probe($id): first(.[] | select(.id == $id));
def pass_event($row): first($row.baseline.passes[] | event | select(. != null));

.[0] as $base | .[1] as $auth | .[2] as $wrong |
require(($base|length)==18 and ($auth|length)==18 and ($wrong|length)==18; "row count") |
require($base == ($wrong|map(without_event)); "wrong-address arm changed native output") |
require(all(range(0;18); . as $r | $base[$r].id == $auth[$r].id and
       $base[$r].id == $wrong[$r].id); "row order") |
[
  range(0;18) as $r | $base[$r] as $row | $row.prompt as $prompt |
  range(0;($auth[$r].baseline.passes|length)) as $phase |
  $auth[$r].baseline.passes[$phase] as $ap |
  $row.baseline.passes[$phase] as $bp |
  $wrong[$r].baseline.passes[$phase] as $wp |
  ($ap|event) as $ae | ($wp|event) as $we |
  select($ae != null) |
  $ae.index as $i |
  require($ap.reply[:$i]==$bp.reply[:$i] and $ap.steps[:$i]==$bp.steps[:$i]; "changed pre-read prefix") |
  require($ap.steps[$i-1].emitted==617 and $ap.steps[$i-1].form==1553 and
          $ae.opener_index==$i-1 and $ae.opener_token==617 and $ae.opener_form==1553 and
          $ae.opener_source==$ap.steps[$i-1].source and
          ($ae.prior_period.index==$i-2) and ($ap.steps[$i-2].emitted==16) and
          ($ae.prior_period.source==$ap.steps[$i-2].source); "unverified physical opener") |
  $ae.assistant_opener_source as $start |
  require($ae.assistant_turn[0] <= $start and $start+3 <= $ae.assistant_turn[1] and
          $prompt[$start:$start+3]==[617,2097,315]; "no authentic assistant triplet") |
  require($ae.applied and $ae.status=="authenticated" and $ae.same_token and
          $ae.expected_source==$start+1 and $ae.expected_source==$ae.proposed_source and
          $ae.expected_token==2097 and $ae.proposed_token==2097 and
          $ae.native==named($bp.steps[$i]) and $ae.final==named($ap.steps[$i]) and
          $ap.steps[$i].source==$start+1 and $ap.steps[$i].emitted==2097 and
          $ap.steps[$i].action=="assistant_next" and $ap.steps[$i].entry==[3,0,0,0,0]; "auth source mismatch") |
  require($we.index==$i and $we.status=="wrong_address" and $we.same_token and
          ($we.applied|not) and $we.expected_source==$start+1 and
          $we.proposed_source!=$start+1 and $prompt[$we.proposed_source]==2097 and
          $we.current_user[0] <= $we.proposed_source and $we.proposed_source < $we.current_user[1] and
          $we.native==$we.final and $we.final==named($bp.steps[$i]); "wrong proposal or refusal mismatch") |
  {id:$row.id, phase:$phase, boundary:$ae.boundary, exhausted:($ae.native==null),
   native_token:$ae.native.token, next_token:$ap.reply[$i+1], prior_terminal:$bp.terminal,
   auth_terminal:$ap.terminal, assistant_start:$start, source:$ae.expected_source,
   wrong_source:$we.proposed_source}
] as $events |
$probes[0] as $ids |
require(all([$ids.pair_exhausted,$ids.repeated_exhausted][]; . as $id |
    any($events[]; .id==$id and .exhausted and .prior_terminal=="exhausted")); "exhausted probes not exercised") |
require(any($events[]; .id==$ids.pair_exhausted and .boundary=="pair_release") and
        any($events[]; .id==$ids.repeated_exhausted and .boundary=="repeated_job_release") and
        any($events[]; .id==$ids.repeated_native and .boundary=="repeated_job_release" and .native_token==2097);
        "release path missing") |
($base|probe($ids.late_extra_you)) as $extra_base |
($auth|probe($ids.late_extra_you)) as $extra_auth |
require(($extra_base.baseline.reply[27]==617) and
        ($extra_base.baseline.reply==$extra_auth.baseline.reply) and
        (pass_event($extra_auth)|.index<27); "late unintended You changed or was armed") |
{rows:($base|length), authentic:($events|length), wrong_refused:($events|length),
 exhausted:([$events[]|select(.exhausted)]|length), native_live:([$events[]|select(.native_token==2097)]|length),
 boundaries:([$events[]|.boundary]|group_by(.)|map({boundary:.[0],count:length})),
 extra_you:{id:$ids.late_extra_you, index:27,retained:true}, events:$events}
