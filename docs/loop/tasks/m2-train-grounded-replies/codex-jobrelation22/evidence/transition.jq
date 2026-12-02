def hist:group_by(.)|map({value:.[0],n:length});
def steps($p;$i):[$p.steps[$i:$i+4][]|{index,emitted,source,form,entry,action,incoming_cursor,lookup_cursor}];
($refs[0]|INDEX(.id)) as $g | ($spans[0]|INDEX(.id)) as $s|
[.[] as $row|$g[$row.id] as $ref|$s[$row.id] as $src|
 $row.baseline.passes|to_entries[]|.key as $attempt|.value as $p|
 $p.role_handoff.release.index as $release|
 select($release!=null and $p.role_handoff.key_recovery.consumed_token==$ref.job[0])|
 ($release+($ref.job|length)) as $after|
 [range(0;([$p.reply,$ref.gold]|map(length)|max))|select($p.reply[.]!=$ref.gold[.])][0] as $bad|
 {id:$row.id,order:$ref.order,ending:$ref.ending,wording:$ref.wording,attempt:$attempt,discarded:$p.discarded,
  home_start:$src.home_entry_start,home_period:$src.home_value_end,
  job_start:$src.job_entry_start,job_period:$src.job_value_end,release:$release,
  native_question_tail:($row.prompt|length)-8,tail_token:$row.prompt[-8],question_mark:$row.prompt[-7],
  observed_relation:steps($p;$release),expected_job:$ref.job,
  physical_value:($p.reply[$release:$after]==$ref.job and
    [$p.steps[$release+3:$after][]|.source]==[range($src.job_entry_start;$src.job_value_end+1)]),
  physical_job:($p.reply[$release:$after]==$ref.job and
    [$p.steps[$release+1:$after][]|.source]==[range($src.job_entry_start-2;$src.job_value_end+1)]),
  after:$after,after_steps:steps($p;$after),
  wrong:(if $bad==null then null else [$bad,$ref.gold[$bad],$p.reply[$bad]] end),
  failed_step:(if $bad==null then null else $p.steps[$bad]|{source,form,entry,action} end),
  terminal:$p.terminal,exhaustion:$p.exhaustion,unresolved:$p.unresolved_missed,
  misses:[ $p.miss_events[]?|{index,form,resolution,failure:.dependency.failure} ],
  tail_belongs_to_question:($row.prompt[-7]==33 and $row.prompt[-8]==(if $ref.ending=="now" then 960 else 2911 end)),
  first_error_after_job:(if $bad!=null then $bad-$after else null end)}]|
{by_phase:[group_by(.discarded)[]|{discarded:first.discarded,rows:length,
 tail_checks:map(.tail_belongs_to_question)|hist,
 whole_physical_job:map(.physical_job)|hist,
 at_sourced_value_release:[.[]|select(.physical_value)]|{rows:length,next_rows:map([.after_steps[0].emitted,.after_steps[0].form,.after_steps[0].entry,.after_steps[0].action])|hist, first_error_relative_to_next:map([.first_error_after_job,.wrong[1],.wrong[2],.terminal])|hist},at_physical_job_release:[.[]|select(.physical_job)]|{rows:length,
 next_rows:map([.after_steps[0].emitted,.after_steps[0].form,.after_steps[0].action])|hist,
 first_error_relative_to_next:map([.first_error_after_job,.wrong[1],.wrong[2],.terminal])|hist},
 error_locations:map([.wrong,.failed_step.form,.failed_step.entry])|hist}],
 examples:[group_by([.discarded,.physical_job,.wrong[1],.wrong[2],.ending])[]|.[0]]}
