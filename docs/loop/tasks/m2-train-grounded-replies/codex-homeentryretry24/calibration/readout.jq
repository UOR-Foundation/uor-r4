def named:
  {token:.words[22], source:.words[21], entry:.words[16:21], previous:.words[14]};

def observed($steps; $tape; $at; $job; $base; $home):
  if $steps==null then null else
    ($base+$job.source_start) as $source |
    ($base+$job.source_period) as $period |
    [$steps[$at:$at+3][]|named] as $opener |
    {
      job_release: ($steps[$at-1] | {offset:($at-1), token:.words[22], source:.words[21], cursor:.ordinary_cursor}),
      job_exact: ([$steps[:$at][].words[22]] == ($job.opener+$job.body)
        and [$steps[($job.opener|length):$at][].words[21]] == [range($source;$period+1)]
        and $tape[$source:$period+1] == $job.body
        and $steps[$at-1].ordinary_cursor == {transition:"released",source:$period}),
      opening:$opener,
      opening_exact: ([$opener[].token]==$home.opener
        and [$opener[].source] == [range($opener[0].source;$opener[0].source+3)]
        and all($opener[]; .source<($tape|length) and $tape[.source]==.token)),
      lower_after_opening:$steps[$at+3].ladder.copy,
      effective_after_opening:($steps[$at+3]|named),
      entry_at_value:$steps[$at+3].home_entry,
      replay:[$steps[$at:$at+3][].retained_opening]
    }
  end;

def grade_summary:
  {ids, exact, stop, steps, first_wrong:(.first_wrong |
    if .==null then null else {offset,expected,actual,expected_piece,actual_piece,reason} end)};

($reference[0]|INDEX(.id)) as $ref |
($grades|INDEX(.label+" "+.id)) as $grade |
[inputs | . as $row | $ref[$row.id] as $r | $row.record.turns as $turns |
  ($turns[0].prompt_ids+$turns[0].reply_ids|length) as $base |
  $turns[1].prompt_ids as $tape | $turns[1].question_reader_trace as $trace |
  $r.units[0] as $job | $r.units[1] as $home | $home.output_start as $at |
  ($base+$home.source_start) as $correct_source |
  observed($trace.first;$tape;$at;$job;$base;$home) as $first |
  observed($trace.retry;$tape;$at;$job;$base;$home) as $retry |
  $trace.home_handoff.checkpoint as $checkpoint |
  $grade[$row.label+" "+$row.id].grade as $g |
  if ($first.job_exact and $first.opening_exact and $retry.job_exact
    and $first.lower_after_opening.source!=$correct_source
    and $first.lower_after_opening.token!=$home.body[0]
    and $first.lower_after_opening.source>=($base)
    and $tape[$first.lower_after_opening.source]==$first.lower_after_opening.token
    and $g.reached and $g.retry) | not then error("invalid source witness "+$row.id+" "+$row.label) else . end |
  if ($row.label|startswith("revised")) then
    if ($retry.opening_exact
      and $trace.home_handoff.retry.action=="complete"
      and $checkpoint.source==($base+$job.source_start)
      and $checkpoint.period==($base+$job.source_period)
      and $checkpoint.prefix==($job.opener+$job.body)
      and $checkpoint.declaration_binding=={ordered_pair:$home.opener[1:],expected_value_source:$correct_source,
        period:($base+$home.source_period)}
      and [$checkpoint.opening[].read] == [$first.opening[]|{token,source,entry}]
      and [$checkpoint.opening[].read] == [$retry.opening[]|{token,source,entry}]
      and [$checkpoint.opening[].before] == [$retry.opening[].previous]
      and $retry.replay[0].action=="replayed"
      and all($retry.replay[]; .action=="replayed" or .action=="native")) | not
    then error("invalid revised replay "+$row.id+" "+$row.label) else . end
  elif $checkpoint!=null or $retry.opening_exact then error("unexpected conditional checkpoint or replay "+$row.id)
  else . end |
  {id:$row.id,fact:$r.fact,arm:$row.label,expected_home:{source:$correct_source, token:$home.body[0]},
    checkpoint:$checkpoint, first:$first, retry:$retry,
    grade:{first:($g.first|grade_summary),returned:($g.returned|grade_summary)}}
] | sort_by(.fact,.arm) |
(if length!=16 then error("unexpected calibration total") else . end) as $rows |
{results:($rows|group_by(.arm)|map({arm:.[0].arm,n:length,
  checkpoint:(map(select(.checkpoint!=null))|length),
  physical_retry_opening:(map(select(.retry.opening_exact))|length),
  first_exact:(map(select(.grade.first.exact))|length),
  first_eos:(map(select(.grade.first.stop=="eos"))|length),
  returned_exact:(map(select(.grade.returned.exact))|length),
  returned_eos:(map(select(.grade.returned.stop=="eos"))|length)})),
 comparisons:($rows|group_by(.id)|map(. as $runs |
  {id:.[0].id,fact:.[0].fact,arms:([ "opener", "both" ] | map(. as $arm |
    ($runs[]|select(.arm=="conditional-"+$arm)) as $old |
    ($runs[]|select(.arm=="revised-"+$arm)) as $new |
    {arm:$arm, first_ids_equal:($old.grade.first.ids==$new.grade.first.ids),
     first_physical_witnesses_equal:($old.first==$new.first),
     returned_ids_equal:($old.grade.returned.ids==$new.grade.returned.ids),
     conditional_first_error:$old.grade.returned.first_wrong,
     revised_first_error:$new.grade.returned.first_wrong}))})),
 evidence:$rows}
