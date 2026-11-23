def hist:group_by(.)|map({value:.[0],n:length});
($refs[0]|INDEX(.id)) as $g|[.[] as $r|$g[$r.id] as $ref|
 $r.baseline.passes|to_entries[]|.key as $attempt|.value as $p|
 select($p.role_handoff.job_period!=null and $ref.order=="home_first")|
 ($p.role_handoff.job_period.index+1) as $next|($p.steps[:$next]|map(select(.emitted==16))|length) as $periods|
 {id:$r.id,attempt:$attempt,discarded:$p.discarded,fourth:($ref.fourth_role//"stop"),periods:$periods,
  expected_next:$ref.gold[$next],after:$next,supplied_plan_third:$ref.job[0],actual:$p.steps[$next].emitted,
  form:$p.steps[$next].form,entry:$p.steps[$next].entry,
  bank_at_next:($p.third_period.state_lookup.index==$next),
  winner:$p.third_period.state_lookup.winner.token,winner_form:$p.third_period.state_lookup.winner.form,
  consumed:$p.instruction_carry.consume,lookup_state:$p.third_period.state_lookup.state,
  finish:{restore:$p.source_finish.restore_index,token:$p.source_finish.restore_token,queued:$p.source_finish.finish_queued_at,consumed:$p.source_finish.finish_consumed_at},
  matches_third:($p.steps[$next].emitted==$ref.job[0]),emission_matches_bank:($p.third_period.state_lookup.winner.token==$p.steps[$next].emitted)}]|
 {phases:[group_by([.discarded,.fourth])[]|{discarded:first.discarded,fourth:first.fourth,n:length,
   actual_periods:map(.periods)|hist,outcomes:map([.expected_next,.actual,.form,.entry,.matches_third])|hist,
   terminal_bank:map([.bank_at_next,.emission_matches_bank,.lookup_state,.winner,.winner_form])|hist,
   request_consumed_at_second:map([.consumed.index==.after,.consumed.state])|hist,
   queued_here:map(.finish.queued==.after)|hist}],examples:[group_by([.discarded,.fourth,.actual])[]|.[0]]}
