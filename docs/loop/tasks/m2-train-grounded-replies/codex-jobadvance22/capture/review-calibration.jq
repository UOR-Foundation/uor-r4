def strip_observation: .baseline.passes |= map(del(.job_advance));
def pass_strip: del(.job_advance);
def require($ok; $id; $why): if $ok then . else error($id + " " + $why) end;
INDEX($manifest[0][]; .id) as $labels |
INDEX($spans[0][]; .id) as $physical |
. as $prior |
$native[0] as $n |
$advance[0] as $a |
require(($prior|length)==384 and ($a|length)==384 and ($n|length)==384; "panel"; "coverage") |
require(($n|map(strip_observation))==$prior; "panel"; "predecessor/native whole-trace parity") |
[range(384) as $r |
  $prior[$r].id as $id |
  $labels[$id].ending as $ending |
  $physical[$id] as $span |
  $a[$r] as $row |
  $n[$r] as $normal |
  require($row.id==$id and $normal.id==$id and $row.prompt==$normal.prompt; $id; "row identity") |
  if $ending != "job" then
    require(($row|strip_observation)==($normal|strip_observation); $id; "present/now whole-trace parity")
  else . end |
  require(($row.baseline.passes|length)==($normal.baseline.passes|length); $id; "pass count") |
  range($row.baseline.passes|length) as $p |
  $row.baseline.passes[$p] as $changed |
  $normal.baseline.passes[$p] as $stock |
  $changed.job_advance.event as $event |
  $stock.job_advance.event as $stock_event |
  if $event.status=="advanced" then
    $event.index as $i |
    $changed.steps[$i] as $step |
    $stock.steps[$i] as $original |
    require($ending=="job" and $stock_event.status=="native" and
      $i==$stock_event.index and
      $event.first_source==11 and $event.span_end==$span.job_value_end and
      $event.incoming_cursor==11 and $event.lookup_cursor==11 and
      $event.native==$stock_event.native and $event.native.source==11 and
      $event.native.token==$row.prompt[11] and $original.source==11 and
      $original.emitted==$row.prompt[11] and
      $changed.steps[$i-1].action=="job_value_user" and $changed.steps[$i-1].source==11 and
      $changed.job_value.event.index==$i-1 and $changed.job_value.event.supplied.source==11 and
      $changed.steps[:$i]==$stock.steps[:$i] and $changed.reply[:$i]==$stock.reply[:$i] and
      $step.proposal_raw==$original.proposal_raw and
      $event.successor==$stock_event.successor and $event.supplied==$event.successor and
      $event.supplied.source==12 and $event.supplied.token==$row.prompt[12] and
      $step.source==12 and $step.emitted==$row.prompt[12] and $step.entry==$event.supplied.entry and
      $step.kind==7 and $step.raw[0]==7 and $step.action=="job_value_advance" and
      $event.emitted_step==$step and $event.next_lookup==$changed.steps[$i+1] and
      ($event.next_lookup==null or $event.next_lookup.incoming_cursor==12) and
      ($event.next_exhaustion==null or $event.next_exhaustion.incoming_cursor==12); $id; "one-step physical advance")
  else
    require(($changed|pass_strip)==($stock|pass_strip) and
      $event.supplied==null and $event.status==$stock_event.status; $id; "unarmed/non-reread parity")
  end |
  {ending:$ending,status:($event.status // "unarmed"),pass:$p}] |
group_by(.ending,.status,.pass) |
map({ending:.[0].ending,status:.[0].status,pass:.[0].pass,count:length})
