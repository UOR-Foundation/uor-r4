def require($ok; $message): if $ok then . else error($message) end;
def decisions($rows): [$rows[].baseline.passes[].assistant_next[]];
def tally: group_by(.) | map({value:.[0],count:length});

$native[0] as $n | $next[0] as $x |
require(($n|length) == 128 and ($x|length) == 128; "row count") |
reduce range(0;128) as $row (.;
  ($n[$row]) as $base | ($x[$row]) as $alt |
  require($base.id == $alt.id and $base.prompt == $alt.prompt; "paired dispatch") |
  reduce range(0;([($base.baseline.passes|length),($alt.baseline.passes|length)]|min)) as $i (.;
    $base.baseline.passes[$i] as $a | $alt.baseline.passes[$i] as $b |
    ($a.post_job.index // null) as $opener |
    require($opener == ($b.post_job.index // null); "opener index") |
    require($opener == null or ($a.steps[:($opener + 1)] == $b.steps[:($opener + 1)]); "paired parity through opener")
  )
) |
decisions($x) as $events |
require(($events | any(.status == "applied")); "historical Next coverage") |
require(($events | all(.[] | select(.status == "applied");
  .phase == "successor" and .realized_next and .realized_source == .candidate_source
  and .realized_token == .candidate_token and .candidate_source == .incoming_cursor + 1
  and .incoming_cursor == .lookup_cursor and .incoming_cursor == .turn_start
  and .realized_source < .turn_end and .native_outcome != "eos")); "realized Next provenance") |
require(($events | all(.[] | select(.phase == "following"); .realized_next == false and .status == "following")); "no repeated Next") |
{rows:($x|length), native:(decisions($n)|map([.phase,.status,.native_outcome])|tally),
 next:($events|map([.phase,.status,.native_outcome])|tally)}
