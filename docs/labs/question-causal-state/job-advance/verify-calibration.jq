def require($condition; $message):
  if $condition then . else error($message) end;
def clean: del(.baseline.passes[].job_advance);
def route: .baseline.passes[].job_advance.event;
($native[0]) as $n | ($advance[0]) as $a |
require(($n | length) == 384 and ($a | length) == 384; "panel size") |
reduce range($n | length) as $i (
  {job:0, present:0, now:0, advanced_passes:0, unavailable_passes:0, unarmed_passes:0};
  $n[$i] as $base | $a[$i] as $changed |
  ($changed.id) as $id |
  ($ending[0][$id] // error("unrecognized row")) as $kind |
  require($base.id == $id and $base.prompt == $changed.prompt; "row identity: \($id)") |
  .[$kind] += 1 |
  .unarmed_passes += ([$changed | route | select(. == null)] | length) |
  .unavailable_passes += ([$changed | route | select(.status == "unavailable")] | length) |
  if $kind != "job" then
    require(($base | clean) == ($changed | clean); "non-job no-op: \($id)") |
    require(all($changed | route; .supplied == null); "unexpected non-job advance: \($id)")
  else
    ($changed.baseline.passes | length) as $passes |
    .advanced_passes += ([$changed | route | select(.status == "advanced")] | length) |
    require(any($changed | route; .status == "advanced"); "missing job advance: \($id)") |
    reduce range($passes) as $p (.;
      $base.baseline.passes[$p] as $b |
      $changed.baseline.passes[$p] as $c |
      $c.job_advance.event as $candidate |
      if $candidate.status == "advanced" then
        $b.job_advance.event as $native |
        $candidate.index as $j |
        require(
          $j == $native.index and $native.status == "native" and
          $candidate.first_source == 11 and $candidate.first_source + 1 < $candidate.span_end and
          $candidate.incoming_cursor == 11 and $candidate.lookup_cursor == 11 and
          $candidate.native == $native.native and $candidate.native.source == 11 and
          $candidate.successor == $native.successor and $candidate.supplied == $candidate.successor and
          $candidate.supplied.source == 12 and $candidate.supplied.token == $changed.prompt[12] and
          $b.steps[$j].source == 11 and $c.steps[$j].source == 12 and
          $b.steps[$j].proposal_raw == $c.steps[$j].proposal_raw and
          $b.steps[:$j] == $c.steps[:$j] and $b.reply[:$j] == $c.reply[:$j] and
          $c.steps[$j].action == "job_value_advance";
          "unverified first divergence for \($id) pass \($p)"
        )
      else .
      end
    )
  end
) |
require(.job == 128 and .present == 128 and .now == 128; "ending census")
