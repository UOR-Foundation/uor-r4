# Token and address fields of the ordinary integer reader's 23-word receipt.
def require($ok; $why): if $ok then . else error($why) end;
def word: type=="number" and .==floor and .>=0 and .<=4294967295;
def address: if .==4294967295 then null else . end;
def read_word($step):
  if $step==null then null else $step.words |
    {token:.[22],source:(.[21]|address),entry:.[16:21]}
  end;
def carried_word($step): $step.words[14]|address;
def physical($read; $tape):
  $read!=null and ($read.source|word) and $read.source<($tape|length)
  and $tape[$read.source]==$read.token;
def reads_from($read; $source; $tape): physical($read;$tape) and $read.source==$source;
def stop_kind($ids):
  if $ids[-1]==1 then "eos" elif ($ids|length)==48 then "limit" else "no_read" end;
def public_stop($kind): {eos:"eos",limit:"max_tokens",no_read:"reader_exhausted"}[$kind];
def first_error($target; $ids; $steps; $from):
  first(range($from; ([$target,$ids]|map(length)|max)) as $i | select($target[$i]!=$ids[$i]) |
    {offset:$i,expected:$target[$i],actual:$ids[$i],read:read_word($steps[$i]),
     reason:(if $ids[$i]==null then "missing" elif $target[$i]==null then "extra"
      elif $ids[$i]==1 then "early_eos" else "wrong_id" end)}) // null;
def capture($trace; $phase):
  $trace[$phase] as $steps | $trace.home_release_no_read[$phase] as $ended |
  $trace.repeat_value_attempts[$phase] as $receipt |
  require($trace.schema=="uor-r4.question-reader-trace/1" and ($trace.first|type)=="array" and
    ($steps==null or (($steps|type)=="array" and ($steps|length)<=48 and
      all($steps[]; (.words|type)=="array" and (.words|length)==23 and all(.words[];word))));
    "bad integer step shape") |
  if $steps==null then
    require($phase=="retry" and $ended==null and $receipt==null; "receipt for an absent attempt") | null
  else
    [$steps[].words[22]] as $ids | stop_kind($ids) as $stop |
    require(($ids[:-1]|index(1))==null and ($ended==null or $stop=="no_read") and
      ($trace.repeat_value_attempts==null or ($receipt.end==$stop and $receipt.steps==($ids|length)));
      "early/spurious EOS, inconsistent stop kind or inconsistent step count") |
    {ids:$ids,steps:$steps,stop:$stop,terminal:$ended,receipt:$receipt}
  end;
def role_bounds($unit; $tape; $base; $end):
  if $unit==null then null else
    {source:($base+$unit.source_start),period:($base+$unit.source_period)} as $span |
    require(($span.source|word) and ($span.period|word) and
      $base+4<=$span.source and $span.source<$span.period and $span.period<$end and
      $unit.body[-1]==16 and $tape[$span.source:$span.period+1]==$unit.body;
      "bound fact IDs and period disagree with the actual user tape") | $span
  end;
def loci($reference; $prompt; $base; $group):
  ($prompt|length)-6 as $end | $prompt[$base:] as $suffix |
  [$reference.units[]? | select(.role=="job")] as $jobs |
  [$reference.units[]? | select(.role=="home")] as $homes |
  require($suffix[:4]==[201,55,2728,28] and $suffix[-6:]==[201,35,560,652,714,28];
    "second-turn role framing disagrees") |
  role_bounds($jobs[0];$prompt;$base;$end) as $job |
  role_bounds($homes[0];$prompt;$base;$end) as $home |
  require($group!="fresh" or ($job!=null and $home!=null and ($jobs|length)==2 and
    $jobs[1].output_start==$reference.home_decision_offset and
    $reference.expected[:$reference.home_decision_offset]==
      ($jobs[0].opener+$jobs[0].body+$homes[0].opener+$homes[0].body) and
    $reference.expected[$reference.home_decision_offset:$reference.decision_offset]==($jobs[1].opener+$jobs[1].body) and
    ($reference.completion=="stop" and $reference.horizon==3 and $reference.expected[$reference.decision_offset:]==[1]
     or $reference.completion=="home" and $reference.horizon==4 and
        $reference.expected[$reference.decision_offset:]==($homes[1].opener+$homes[1].body+[1]) and
        $homes[1].output_start==$reference.decision_offset) and
    ($reference.expected|length)<=48 and $job.source!=$home.source and
    $prompt[$job.source]==$prompt[$home.source] and $prompt[$job.source+1]!=$prompt[$home.source+1]);
    "fresh target or equal-ID wrong-address locus disagrees") |
  {job:$job,home:$home,user:[$base+4,$end],
   job_opening:$jobs[0].opener,home_opening:$homes[0].opener,
   equal_first:(if $job==null or $home==null then null else $prompt[$job.source]==$prompt[$home.source] end),
   distinct_next:(if $job==null or $home==null then null else $prompt[$job.source+1]!=$prompt[$home.source+1] end)};
def trajectory($lane; $prompt; $value_at; $span):
  if $value_at==null or $span==null then null else
    ($span.period-$span.source+1) as $size |
    [range(0;$size) as $i |
      $lane.steps[$value_at+$i] as $step | ($span.source+$i) as $source |
      {offset:($value_at+$i),expected_source:$source,expected_token:$prompt[$source],
       read:read_word($step),carried:carried_word($step),cursor:$step.ordinary_cursor} |
      .+{physical:reads_from(.read;$source;$prompt),
        verified:(.cursor.source==$source and ($i==0 or .read.entry==[3,0,0,0,0]) and
          (if $i==0 then .cursor.transition=="acquired" and .cursor.period==$span.period
           elif $i==($size-1) then .cursor.transition=="released" and .carried==($source-1)
           else .cursor.transition=="advanced" and .cursor.period==$span.period and .carried==($source-1) end))}
    ] as $reads |
    {at:$value_at,period:($value_at+$size-1),span:$span,reads:$reads,
     physically_complete:all($reads[];.physical),cursor_complete:all($reads[];.physical and .verified)}
  end;

# Store only per-case input and process bytes; graders consume each file once.
def control_projection:
  .turns |= map(.question_reader_trace |= (
    del(.selection,.repeat_value_attempts) |
    .first |= map(del(.repeat_value_entry,.third_release_action)) |
    if .retry==null then . else .retry |= map(del(.repeat_value_entry,.third_release_action)) end |
    if .home_release_no_read==null then . else
      .home_release_no_read |= (delpaths([paths | select(.[-1]=="repeat_value_entry" or .[-1]=="third_release_action")])) |
      if all(.home_release_no_read[]; .==null or .=={}) then del(.home_release_no_read) else . end
    end));
def views($set; $id):
  $set.plain as $plain | $set.trace as $trace | $set.replay as $replay |
  require($plain!=null and $trace!=null and $replay!=null and
    $trace==$replay and ($trace|del(.turns[].question_reader_trace))==$plain;
    "plain/trace/replay mismatch for " + $id) | $trace;
