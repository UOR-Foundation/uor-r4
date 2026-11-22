def must($condition; $error): if $condition then . else error($error) end;
def event: .home_handoff.event;
def occurrence_counts: group_by(.) | map({status:.[0], count:length});
def pass_checks($id; $prompt; $base; $wrong):
  . as $r |
  must($base != null; "missing prior pass for " + $id) |
  must($r.assistant_next == $base.assistant_next; "assistant Next drift for " + $id) |
  if event.status != "latched" then
    must(($r | del(.home_handoff)) == ($base | del(.home_handoff)); "nontrigger drift for " + $id)
  else
    event as $e |
    ($base | event) as $b |
    ($wrong | event) as $w |
    ($r.steps[$e.index]) as $first |
    must($e.token == $prompt[$e.expected_source] and $e.realized_source == $e.expected_source
      and $e.winning_copy_source == $e.expected_source and $e.comparison_source == $e.expected_source
      and ($e.ladder_winner == "copy_without_row" or $e.ladder_winner == "copy_over_row");
      "unauthenticated earlier read for " + $id) |
    must($b.status == "baseline" and $b.winning_copy_source == $e.expected_source
      and $b.realized_source == null and $w.winning_copy_source == $e.expected_source;
      "incompatible predecessor observation for " + $id) |
    (if $w.status == "wrong_address" then
      must($w.comparison_source == $w.rival_source and $w.rival_source != $e.expected_source
        and $prompt[$w.rival_source] == $e.token and $w.realized_source == null;
        "wrong control lacks a distinct same-ID real address for " + $id)
    else
      must($w.status == "missing_rival" and $w.rival_source == null and $w.realized_source == null;
        "missing-rival control is ambiguous for " + $id)
    end) |
    must($r.steps[:$e.index] == $base.steps[:$e.index]
      and $r.reply[:($e.index + 1)] == $base.reply[:($e.index + 1)]
      and $first.proposal_raw == $base.steps[$e.index].proposal_raw
      and $first.source == $e.expected_source and $first.action == "home_handoff";
      "divergent prefix or entry for " + $id) |
    must(all($r.home_span.events[] | select(.copy_action == "entry" or .copy_action == "native_next");
      .source_matches and .matched and $prompt[.actual_source] == .actual_token);
      "invalid carried source for " + $id) |
    if $r.home_handoff.period != null then
      $r.home_handoff.period as $period |
      $r.home_handoff.release as $release |
      must($period.source == $r.home_span.period_source and $period.emitted == 16
        and $prompt[$period.source] == 16;
        "invalid completed period for " + $id) |
      if $release == null then
        must($r.terminal == "cap" and $r.home_span.release_pending_at_end;
          "release disappeared after completed period for " + $id)
      else
        must($release.index == $period.index + 1 and $release.incoming_cursor == $period.source
          and $release.lookup_cursor == $period.source and $release.state != null
          and ($release.step != null or $release.exhaustion != null);
          "release misses actual period or subsequent proposal for " + $id)
      end
    else . end
  end;
($base[0]) as $b | ($real[0]) as $r | ($wrong[0]) as $w |
must(($b|length)==128 and ($r|length)==128 and ($w|length)==128; "historical row count") |
[
  range(0; $r|length) as $i |
  $r[$i] as $candidate |
  $b[$i] as $baseline |
  $w[$i] as $control |
  must($baseline.id == $candidate.id and $control.id == $candidate.id
    and $baseline.prompt == $candidate.prompt and $control.prompt == $candidate.prompt;
    "row alignment") |
  $candidate.baseline.passes[] | .empty_read as $retry |
  pass_checks($candidate.id; $candidate.prompt;
    ($baseline.baseline.passes | map(select(.empty_read == $retry)) | first);
    ($control.baseline.passes | map(select(.empty_read == $retry)) | first))
] as $passes |
[$r[].baseline.passes[-1]] as $retained |
[$w[].baseline.passes[-1] | event.status] as $wrong_status |
must(any($retained[]; event.status == "latched"); "no retained historical latch") |
must(any($wrong_status[]; . == "wrong_address"); "no historical active same-ID wrong control") |
{
  checked_candidate_passes: ($passes | length),
  all_candidates: ([$passes[] | event.status] | occurrence_counts),
  retained_candidates: ([$retained[] | event.status] | occurrence_counts),
  retained_controls: ($wrong_status | occurrence_counts),
  retained_candidate_periods: ([$retained[] | select(.home_handoff.period != null)] | length),
  retained_candidate_release_states: ([$retained[] | .home_handoff.release.state | select(. != null)] | occurrence_counts)
}
