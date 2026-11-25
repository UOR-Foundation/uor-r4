def read:
  {token:.words[22],source:.words[21],entry:.words[16:21],previous:.words[14]};
def pass:
  {exact,stop,steps,first_wrong:(.first_wrong|if .==null then null else
    {offset,expected,actual,expected_piece,actual_piece,reason} end)};
def bindings($tape; $start; $end; $pair; $correct; $lower):
  [range($start;$end-2) as $at | select($tape[$at:$at+2]==$pair) |
    first(range($at+2;$end) as $p | select([16,33,3] | index($tape[$p])) | $p) as $period |
    {pair_sources:[$at,$at+1],following_source:($at+2),following_id:$tape[$at+2],
     sentence_end_source:$period,sentence_end_id:$tape[$period],
     origin:(if $at+2==$correct then "declaration" elif $at+2==$lower then "instruction" else "other" end)}];

($reference[0]|INDEX(.id)) as $refs |
($grades|INDEX(.label+" "+.id)) as $grades_by_case |
[inputs | . as $row | $refs[$row.id] as $ref | $row.record.turns as $t |
  ($t[0].prompt_ids+$t[0].reply_ids|length) as $base |
  $t[1].prompt_ids as $tape | $t[1].question_reader_trace as $trace |
  $ref.units[0] as $job | $ref.units[1] as $home | $home.output_start as $at |
  ($base+$job.source_start) as $job_start | ($base+$job.source_period) as $period |
  ($base+$home.source_start) as $correct |
  $trace.first[$at+3].ladder.copy as $lower |
  [$trace.first[$at:$at+3][]|read] as $opening |
  [$opening[].token] as $tokens | $tokens[1:] as $pair |
  ($base+4) as $user_start | (($tape|length)-6) as $user_end |
  bindings($tape;$user_start;$user_end;$pair;$correct;$lower.source) as $binding |
  $grades_by_case[$row.label+" "+$row.id].grade as $g |
  if ($tape[$base:$user_start]!=[201,55,2728,28] or $tape[$user_end:]!=[201,35,560,652,714,28]) then
    error("unexpected role framing "+$row.id)
  elif (all([$trace.first,$trace.retry][]; . as $steps |
    ([$steps[:$at][].words[22]]==($job.opener+$job.body)
     and [$steps[($job.opener|length):$at][].words[21]]==[range($job_start;$period+1)]
     and $tape[$job_start:$period+1]==$job.body
     and $steps[$at-1].ordinary_cursor=={transition:"released",source:$period}))|not) then
    error("unverified original job release "+$row.id)
  elif ($tokens!=$home.opener or [$opening[].source]!=[range($opening[0].source;$opening[0].source+3)]
    or (all($opening[]; .source<($tape|length) and $tape[.source]==.token)|not)) then
    error("unverified first opening "+$row.id)
  elif ($binding|map(.origin))!=["declaration","instruction"]
    or ($binding|map(.sentence_end_id))!=[16,16] or $lower.token!=$binding[1].following_id
    or $binding[0].following_id!=$home.body[0] or $lower.token==$home.body[0] then
    error("unverified duplicate signature or lower copy "+$row.id)
  elif $trace.home_handoff.checkpoint!=null or $trace.home_handoff.retry!=null or
    ([$trace.retry[$at:$at+3][].words[22]]==$home.opener) then
    error("unexpected checkpoint or retained opener "+$row.id)
  else . end |
  {id:$row.id,fact:$ref.fact,arm:$row.label,user_range:[$user_start,$user_end],
   job_release:{offset:($at-1),source:$period,token:$tape[$period]},
   opening:$opening,signature:$pair,bindings:$binding,
   later:{offset:($at+3),lower:$lower,effective:($trace.first[$at+3]|read),
     entry_decision:$trace.first[$at+3].home_entry.decision,
     entry_reason:$trace.first[$at+3].home_entry.reason},
   first:($g.first|pass),returned:($g.returned|pass)}] |
sort_by(.fact,.arm) |
if length!=16 then error("unexpected record count") else . end |
{records:length, results:(group_by(.arm)|map({arm:.[0].arm, cases:length,
  first_exact:(map(select(.first.exact))|length), first_eos:(map(select(.first.stop=="eos"))|length),
  returned_exact:(map(select(.returned.exact))|length), returned_eos:(map(select(.returned.stop=="eos"))|length)})),
 cases:(group_by(.fact)|map({id:.[0].id,fact:.[0].fact,user_range:.[0].user_range,job_release:.[0].job_release,
   signature:.[0].signature,opening:.[0].opening,bindings:.[0].bindings,
   later:.[0].later,first:.[0].first,returned:.[0].returned,
   streams:(map({arm,later,first,returned}))}))}
