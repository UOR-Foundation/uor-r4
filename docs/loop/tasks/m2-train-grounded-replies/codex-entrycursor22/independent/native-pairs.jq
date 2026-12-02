def require($ok; $why):
  if $ok then . else error($why) end;

INDEX($baseline[]; .id) as $base |
require(($direct|length) == ($base|length) and ($direct|map(.id)|unique|length) == ($base|length);
  "physical row census") |
[$direct[] | .id as $id | . as $row | $base[$id] as $old |
  require(.prompt == $old.prompt and .route == $old.route; $id + ": prompt or form route changed") |
  .passes | to_entries[] | .key as $i | .value |
  ($old.passes[$i] // null) as $prior |
  require($prior != null or $i == 1; $id + ": first pass missing") |
  if $prior == null then {pass:$i,condition:"new actual retry",armed}
  elif .armed then
    .entry as $entry |
    require($entry != null and $entry == $prior.entry and
      .physical.opening_reads == $prior.physical.opening_reads and
      .physical.steps[:$entry+1] == $prior.physical.steps[:$entry+1] and
      .physical.job_value.event.emitted_step == $prior.physical.job_value.event.emitted_step;
      $id + ": physical transition differed before end of the verified entry") |
    {pass:$i,condition:"direct after equal entry",armed}
  else
    require(.physical == $prior.physical; $id + ": an unarmed corresponding pass diverged") |
    {pass:$i,condition:"unarmed raw parity",armed}
  end] |
  {rows:($direct|length),compared:(group_by([.pass,.condition,.armed]) |
    map({pass:.[0].pass, condition:.[0].condition, armed:.[0].armed, count:length}))}
