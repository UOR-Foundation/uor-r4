# Reconstruct the writer's local choice using the logged rows in Ladder::held
# order. A matching copy candidate alone never proves that the writer used it.
def selected_copy($step):
  $step.ladder as $l |
  if ($step.words[0] != 2 and $step.words[0] != 3) or
     ($step.words[21] != 4294967295) or $l.copy == null
  then null else
    ([ $l.rows[].row | select(.output != null) ] | first // null) as $output |
    ([ $l.rows[].row | select(.trust != null and .trust != [0,0]) ] | first // null) as $judge |
    if $l.token==$step.words[22] and $l.copy.token==$step.words[22] and
      ($output==null or ($output.output!=$l.copy.token and $judge.trust[0]>$judge.trust[1]))
    then $l.copy else null end
  end;

def reads($unit; $start; $steps; $prompt):
  ($unit.output_start+($unit.opener|length)) as $entry |
  [range(0; $unit.body|length) as $i |
    ($start + $unit.source_start + $i) as $expected |
    $steps[$entry+$i] as $step |
    selected_copy($step) as $copy |
    {at:($entry+$i), expected_address:$expected, expected_id:$unit.body[$i],
      named_address:(if $step.words[21]==4294967295 then null else $step.words[21] end),
      ladder_address:$copy.source, actual_id:$step.words[22],
      expected_on_tape:($prompt[$expected]==$unit.body[$i])}];

($reference[0] | INDEX(.id)) as $refs |
[inputs | . as $row |
  $refs[$row.id] as $gold |
  select($gold.cohort=="roles" and $gold.role=="home") |
  .record.turns as $turns |
  ($turns[0].prompt_ids|length)+($turns[0].reply_ids|length) as $start |
  $turns[1].question_reader_trace as $trace |
  ($trace.retry // $trace.first) as $steps |
  $gold.units[0] as $unit |
  reads($unit; $start; $steps; $turns[1].prompt_ids) as $reads |
  {id:$row.id,wording:$gold.wording,style:$gold.style,
    opening:([$steps[:3][].words[22]]==$unit.opener),
    named_entry:($reads[0].named_address==$reads[0].expected_address),
    ladder_entry:($reads[0].ladder_address==$reads[0].expected_address),
    ladder_through_period:($reads|all(.[];
      .ladder_address==.expected_address and .actual_id==.expected_id and .expected_on_tape)),
    reads:$reads}]
