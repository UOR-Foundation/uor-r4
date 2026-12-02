# Post-capture address readback for the original-job, correct-final-action arm.
# Supply the raw rows with --slurpfile raw and the primary rows.json as input.
def decoded: if .==4294967295 then null else . end;
def physical_read($step; $tape):
  if $step==null then null else
    ($step.words[21]|decoded) as $source |
    {id:$step.words[22],source:$source,
     on_tape:($source!=null and $source>=0 and $source<($tape|length) and $tape[$source]==$step.words[22])}
  end;
def stage($g;$r):
  $g.first_wrong.offset as $at | $g.units[3] as $home |
  if $at==null then "exact"
  elif $at < $r.decision_offset then "before third release"
  elif $at == $r.decision_offset then "third release"
  elif $home==null then "after requested stop"
  elif $at < $home.output_start+3 then "fourth opening"
  elif $at < $home.output_start+3+($home.expected_addresses[1]-$home.expected_addresses[0]+1)
    then "fourth value or period"
  else "after fourth period" end;
def count_by(f): group_by(f)|map({key:(.[0]|f),n:length});
($raw|INDEX(.id)) as $by |
[.[] as $r | $by[$r.id].record.turns as $turns |
 $turns[0] as $prior | $turns[1] as $turn |
 ($prior.prompt_ids|length) as $prior_start |
 ($prior_start+($prior.reply_ids|length)) as $prior_end |
 $turn.question_reader_trace as $trace |
 ["first","returned"][] as $phase |
 (if $phase=="returned" and $trace.retry!=null then "retry" else "first" end) as $actual |
 $r.grade[$phase] as $g | $trace[$actual] as $steps | $trace.repeat_value_attempts[$actual].release as $release |
 $g.first_wrong as $wrong | $release.output as $at | $release.home_opening_earlier as $earlier |
 ($turn.prompt_ids+$g.ids) as $tape |
 {id:$r.id,phase:$phase,order:$r.order,requested:$r.completion,value:$g.units[3].value,
  stage:stage($g;$r),offset:$wrong.offset,expected:$wrong.expected,actual:$wrong.actual,
  pieces:[$wrong.expected_piece,$wrong.actual_piece],decision:$at,
  prior_reply_range:[$prior_start,$prior_end],earlier:$earlier,
  observed_original:($earlier!=null and $earlier>=$prior_start and $earlier+3<=$prior_end and
      $turn.prompt_ids[:$prior_end]==($prior.prompt_ids+$prior.reply_ids) and
      $turn.prompt_ids[$earlier:$earlier+3]==[617,2097,315]),
  fourth_selected:($release.selected.source//null),
  next_three:(if $r.completion=="home" and $at!=null then
      [range($at;$at+3) as $n|physical_read($steps[$n];$tape)] else [] end),
  fourth_original:($g.units[3].through_period//false),fourth_entry:$g.units[3].entry,
  wrong_read:physical_read((if $wrong==null then null else $steps[$wrong.offset] end);$tape),
  wrong_copy:$wrong.selected.native_copy,termination:$g.stop}] |
 {arm:"job-correct", phases:(group_by(.phase)|map({phase:.[0].phase,
     earlier_opener_in_actual_assistant:map(select(.observed_original))|length,
     fourth_home_openers_verified:map(select(.requested=="home" and .fourth_selected!=null and
         .next_three[0].id==617 and .next_three[0].source==.fourth_selected and .next_three[0].on_tape))|length,
     fourth_opening_ids:([.[]|select(.requested=="home")]|count_by([.next_three[]|.id])),
     fourth_original_through_period:map(select(.requested=="home" and .fourth_original))|length,
     outcomes:count_by([.requested,.stage,.expected,.actual,.pieces]),
     examples:([.[]|select(.requested=="home")]|group_by([.stage,.expected,.actual])|map(.[0]))}))}
