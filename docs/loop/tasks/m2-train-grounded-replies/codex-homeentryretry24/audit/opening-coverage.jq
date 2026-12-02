def physical($first; $at; $tape):
  [$first[$at:($at+3)][].words[21]] as $sources |
  ($sources[0]!=null and $sources[0]<4294967295
   and $sources==[range($sources[0];$sources[0]+3)]
   and all(range(0;3); . as $i |
     ($tape+[$first[:($at+$i)][].words[22]])[$sources[$i]]==$first[$at+$i].words[22]));
def tally: group_by(.)|map({value:.[0],count:length});
def stats:
  {issued:length, job_release:([.[]|select(.job_release)]|length),
   true_first_job_eos:([.[]|select(.job_release and .actual_eos)]|length),
   physical_home_opening:([.[]|select(.job_release and .home_opening)]|length),
   saved:([.[]|select(.checkpoint)]|length),
   job_release_without_checkpoint:([.[]|select(.job_release and .home_opening and (.checkpoint|not))]|length),
   unsaved_lower:([.[]|select(.job_release and .home_opening and (.checkpoint|not))|.first_lower]|tally),
   returned_native_stop:([.[]|select(.native_stop)]|length),
   retry_home_opening:([.[]|select(.retry_opening)]|length)};

($raw | INDEX(.id)) as $by_id |
([$reference[0][].units[] | select(.role=="home") | .opener] | unique) as $openings |
if ($openings|length) != 1 then error("first home opening is ambiguous") else . end |
($openings[0]) as $home |
[$reference[0][] as $ref | $by_id[$ref.id].record.turns as $turns |
 ($turns[0].prompt_ids + $turns[0].reply_ids | length) as $base |
 ($turns[1].prompt_ids) as $tape | $turns[1].question_reader_trace as $trace |
 ($trace.first // []) as $first | ($trace.retry // []) as $retry |
 ($ref.units[0].opener + $ref.units[0].body) as $job |
 ($job|length) as $at | ($base + $ref.units[0].source_period) as $period |
 ($ref.units[0].body|length) as $width |
 ({id:$ref.id, horizon:$ref.horizon, completion:$ref.completion, order:$ref.order,
   job_release:([$first[:$at][].words[22]]==$job
     and [$first[($at-$width):$at][].words[21]] == [range($period-$width+1;$period+1)]
     and $first[$at-1].ordinary_cursor.transition=="released"),
   actual_eos:([$first[$at:][]|.words[22]]==[1]),
   home_opening:([$first[$at:($at+3)][].words[22]]==$home and physical($first;$at;$tape)),
   checkpoint:($trace.home_handoff.checkpoint!=null),
   retry_opening:([$retry[$at:($at+3)][].words[22]]==$home and physical($retry;$at;$tape)),
   native_stop:($retry[$at].retained_opening.reason=="native_stop"),
   first_lower:(if $first[$at+3].ladder.copy==null then "not_present"
     elif $first[$at+3].ladder.copy.source < $base then "earlier_history"
     else "current_or_later" end), first_lower_source:$first[$at+3].ladder.copy.source})] |
{overall:stats, by_request:(group_by([.horizon,.completion])|map({horizon:.[0].horizon,completion:.[0].completion}+stats)),cases:.}
