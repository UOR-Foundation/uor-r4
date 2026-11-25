($codec[0].model.vocab | to_entries |
  map({key:(.value|tostring),value:.key}) | from_entries) as $pieces |
def surface($id):
  if $id == null then null else $pieces[$id|tostring] | sub("^Ġ"; " ") end;
def source_address($gold; $prefix; $offset):
  first(($gold.units // [])[] | . as $u |
    ($u.output_start + ($u.opener|length)) as $entry |
    select($offset >= $entry and $offset < $entry + ($u.body|length)) |
    ($prefix + $u.source_start + $offset - $entry)) // null;
def address($step):
  $step.words[21] | if type=="number" and .<4294967295 then . else null end;
def locus($gold; $raw; $trial; $bad):
  if $bad == null then null else
    ($raw[0].prompt_ids|length) + ($raw[0].reply_ids|length) as $prefix |
    $trial[$bad.offset] as $step |
    address($step) as $actual_address |
    source_address($gold; $prefix; $bad.offset) as $gold_address |
    $bad + {expected_piece:surface($bad.expected), actual_piece:surface($bad.actual),
       expected_address:$gold_address, actual_address:$actual_address,
       actual_address_piece:(if $actual_address==null then null else
           surface($raw[1].prompt_ids[$actual_address]) end),
       ladder:$step.ladder.copy, cursor:$step.ordinary_cursor}
  end;
($reference[0] | INDEX(.id)) as $gold |
($raw | INDEX(.id)) as $transcripts |
[.[] as $row |
  $transcripts[$row.id].record.turns as $turns |
  $turns[1].question_reader_trace as $trace |
  $row[$arm] as $grade |
  {id:$row.id,role:$row.role,style:$row.style,wording:$row.wording,reached:$grade.reached,retry:$grade.retry,
   role_altered:($trace.role_acquisition.changed_opening // false),acquisition:$trace.role_acquisition,
   first:locus($gold[$row.id]; $turns; $trace.first; $grade.first.first_wrong),
   returned:locus($gold[$row.id]; $turns; ($trace.retry // $trace.first); $grade.returned.first_wrong)}]
