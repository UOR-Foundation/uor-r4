def check($ok; $message): if $ok then . else error($message) end;
def read: {token,source,entry};
def emitted: if . == null then null else {token:.emitted,source,entry} end;
def stock:
  if . == null or .stock_token == null then null
  else {token:.stock_token,source:.stock_source,entry:.proposal_raw[16:21]} end;
def unmark:
  .baseline.passes |= map(
    .role_handoff.mode = "handoff-key" | del(.role_handoff.relation)
  );
def event: .role_handoff.relation.event;
($baseline[0] | INDEX(.id)) as $frozen |
($inputs[0].rows | INDEX(.id)) as $rows |
check(length == ($frozen|length) and length == ($rows|length) and (map(.id)|unique|length) == length;
  "calibration population changed") |
[.[] |
  . as $row |
  $frozen[.id] as $old |
  check(.prompt == $rows[$row.id].prompt and .prompt == $old.prompt; "prompt mismatch " + .id) |
  check($mode != "relation-wrong" or unmark == $old; "wrong-address path diverged " + .id) |
  .baseline.passes | to_entries[] |
  .key as $attempt | .value | . as $pass |
  event as $event |
  if $event == null then
    check(.role_handoff.key_recovery.status != "consumed" or
      (.reply|length) <= .role_handoff.release.index + 1; "consumed gate missed " + $row.id)
  else
    $event.index as $i |
    .steps[$i] as $actual |
    $old.baseline.passes[$attempt] as $prior |
    check(.role_handoff.key_recovery.status == "consumed"
      and .role_handoff.key_recovery.consumed_token == .reply[$i-1]
      and .role_handoff.release.index + 1 == $i
      and ($event.emitted | read) == ($actual | emitted | read);
      "relation gate or emitted receipt mismatch " + $row.id) |
    check($prior == null or (
      .reply[:$i] == $prior.reply[:$i] and
      ($event.proposal | read) == ($prior.steps[$i] | stock | read)
    ); "frozen native proposal mismatch " + $row.id) |
    check($event.question_tail_address == null or (
      $event.question_tail_address == ($row.prompt|length)-8
      and $row.prompt[$event.question_tail_address] == $event.question_tail_token
      and $row.prompt[$event.question_tail_address + 1] == 33
    ); "question-tail coordinate mismatch " + $row.id) |
    if $mode == "relation-veto" and $event.status == "question_pointer_vetoed" then
      check($event.rejected == $event.proposal and $event.proposal.entry[0] == 2
        and $event.proposal.source == $event.question_tail_address
        and ($event.selected == null or $event.selected.entry[0] != 2
          or $event.selected.source != $event.question_tail_address);
        "veto failed to remove its physical winning pointer " + $row.id)
    elif $mode == "relation-source" and $event.status == "authenticated" then
      $rows[$row.id].job_entry_start as $value |
      $event.period_address as $period |
      $event.expected_source as $source |
      .role_handoff.job_reads as $reads |
      check($value == $event.value_address and $source == $value-2
        and $event.expected_token == $row.prompt[$source]
        and $event.candidate == $event.emitted and $event.candidate.source == $source
        and $event.same_token and $event.candidate_cursor == $source-1
        and $event.rejected == null and $period > $value
        and $row.prompt[$value-2:$value] == [1541,435] and $row.prompt[$period] == 16
        and .role_handoff.job_entry.index == $i+2
        and .role_handoff.job_entry.expected_source == $value
        and .role_handoff.job_period.source == $period
        and ($reads|length) == $period-$source+1
        and all(range(0;$reads|length); . as $step |
          ($source + $step) as $address |
          $reads[$step] as $r |
          $pass.steps[$i+$step] as $output |
          $r.index == $i+$step and $r.source == $address and $r.cursor == $address-1
          and $r.token == $row.prompt[$address] and $r.source == $output.source
          and $r.token == $output.emitted and $output.kind == 9 and $output.action == "role_job_copy"
          and ($step == 0 or ($r.incoming_cursor == $address-1 and $r.lookup_cursor == $address-1))
        ); "authenticated span failed addressed replay " + $row.id)
    elif $mode == "relation-wrong" and $event.status == "wrong_address" then
      check($event.rejected == $event.candidate and $event.candidate.source != $event.expected_source
        and $event.same_token and $event.candidate.token == $event.expected_token
        and $row.prompt[$event.candidate.source] == $event.expected_token
        and $event.selected == $event.proposal
        and (.role_handoff.job_reads | length) == 0;
        "wrong-address control did not reject a physical same-ID read " + $row.id)
    else .
    end
  end |
  {
    attempt:$attempt, terminal:.terminal,
    status:($event.status // "ineligible"),
    selected_kind:(if $event == null then null elif $event.selected == null then "none"
      elif $event.selected.ladder_winner != null then "ladder" else "row" end),
    released_period:(.role_handoff.job_period != null),
    emitted:($event.emitted.token // null),
    next:(if .role_handoff.job_period == null then null
      else .reply[.role_handoff.job_period.index+1] end)
  }
] as $traces |
($traces | map(select(.status != "ineligible")) | length) as $eligible |
check($eligible > 0; "no historical saved opening") |
{
  rows:length,
  attempts: ($traces | group_by(.attempt) | map({
    attempt: .[0].attempt,
    passes:length,
    statuses:(group_by(.status)|map({key:.[0].status,value:length})|from_entries),
    selected:(map(select(.selected_kind != null))|group_by(.selected_kind)
      |map({key:.[0].selected_kind,value:length})|from_entries),
    period:map(select(.released_period))|length,
    post_period_token:(map(select(.released_period))|group_by(.next)|map({token:.[0].next,count:length}))
  }))
}
