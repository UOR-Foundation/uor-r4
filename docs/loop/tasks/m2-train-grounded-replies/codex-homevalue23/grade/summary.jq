def count_if(f): map(select(f)) | length;
def marks($phase):
  if $phase=="first" then .rows|map_values(.[0]) else .rows|map_values(.[-1]) end;
def progress:
  {rows:length, retry:count_if(.attempt==1),
   eos:count_if(.terminal=="eos"), exhaust:count_if(.terminal=="exhausted"), cap:count_if(.terminal=="cap"),
   literal_exact:count_if(.literal_exact), physical_exact:count_if(.physical_exact),
   you:count_if(.home.you), live:count_if(.home.live), in:count_if(.home.in),
   surface_value_start:count_if(.home.surface_value_start),
   physical_value_start:count_if(.home.physical_value_start), surface_period:count_if(.home.surface_period),
   physical_period:count_if(.home.physical_period), cursor_through_period:count_if(.home.cursor_through_period),
   eos_after_physical_period:count_if(.home.eos_after_physical_period),
   event_status:(map(.event.status // "unreached")|group_by(.)|map({key:.[0],value:length})|from_entries),
   after_physical_period:(map(select(.home.physical_period) |
      .home.after_period|{state,token:.step.emitted,action:.step.action} ) | group_by(.) |
      map({next:.[0],rows:length})),
   after_applied_entry:(map(select(.event.applied) |
      .event_copy|{physical_period,cursor_through_period,existing_release_observed,state:.after_period.state,
                   token:.after_period.step.emitted,action:.after_period.step.action})|group_by(.)|
      map({result:.[0],rows:length})),
   physical_first_wrong:(map(.physical_first_wrong|if .==null then null else [.index,.expected,.actual] end)
     |group_by(.)|map({wrong:.[0],rows:length})),
   literal_first_wrong:(map(.literal_first_wrong|if .==null then null else [.index,.expected,.actual] end)
     |group_by(.)|map({wrong:.[0],rows:length}))};
def class:
  if .terminal=="stop" then "stop"
  elif .baseline.physical_exact then "passing_home"
  elif .baseline.home.in and (.baseline.home.physical_value_start|not) then "reached_in_without_original_entry"
  elif .baseline.home.in and .baseline.home.physical_period and .baseline.home.after_period.state=="exhausted" then
    "exhausted_after_physical_period"
  elif .baseline.home.surface_period and .baseline.home.after_period.step.emitted==617 then
    (if .baseline.home.physical_period then "extra_opener_after_physical_period" else "extra_opener_after_surface_period" end)
  elif .baseline.home.you and (.baseline.home.in|not) and .baseline.terminal=="exhausted" then "exhausted_during_home_opener"
  elif .baseline.home.you then "other_reached_home"
  else "unreached_home_opener" end;
def delta(f): {gains:count_if((.baseline|f|not) and (.auth|f)),
                 losses:count_if((.baseline|f) and (.auth|f|not))};
def per_arm: {baseline:(map(.baseline)|progress),auth:(map(.auth)|progress),wrong:(map(.wrong)|progress)};
def compare:
  {arms:per_arm,physical_exact_change:delta(.physical_exact),literal_exact_change:delta(.literal_exact),
   physical_first_error_later:count_if(.baseline.physical_first_wrong!=null and
     (.auth.physical_first_wrong==null or .auth.physical_first_wrong.index>.baseline.physical_first_wrong.index)),
   physical_first_error_earlier:count_if(.auth.physical_first_wrong!=null and
     (.baseline.physical_first_wrong==null or .auth.physical_first_wrong.index<.baseline.physical_first_wrong.index)),
   authentic_opportunity:count_if(.auth.event.applied==true),
   authentic_entry_with_equal_token_refused:count_if(.auth.event.applied==true and .wrong.event.status=="wrong_address"),
   treatment_event_at_target_position:count_if(.auth.event.applied==true and .auth.home.you and
      .auth.event.index==.home_offset+3),
   authenticated_entry_cursor_completed:count_if(.auth.event.applied and .auth.event_copy.cursor_through_period),
   authenticated_entry_released:count_if(.auth.event.applied and .auth.event_copy.existing_release_observed),
   authenticated_entry_eos:count_if(.auth.event.applied and .auth.event_copy.eos_after_physical_period),
   physical_gains_at_authenticated_entry:count_if((.baseline.physical_exact|not) and .auth.physical_exact and
      .auth.event.applied and .auth.event.index==.home_offset+3),
   retries_avoided:count_if(.baseline.attempt==1 and .auth.attempt==0),
   retries_added:count_if(.baseline.attempt==0 and .auth.attempt==1)};
def at($phase): map(. as $row | marks($phase)+($row|{id,terminal,order,terminal_pair,order_pair,home_offset,repeat_job}) | .+{class:class});
def grouping:
  {rows:length,all:compare,
   by_baseline:(group_by(.class)|map({key:.[0].class,value:compare})|from_entries),
   by_reference:(group_by([.terminal,.repeat_job,.order])|map({terminal:.[0].terminal,repeat_job:.[0].repeat_job,order:.[0].order,result:compare}))};
def paired($axis):
  group_by(.[$axis]) |
  map({baseline:all(.[];.baseline.physical_exact),auth:all(.[];.auth.physical_exact),wrong:all(.[];.wrong.physical_exact)}) |
  {rows:length,baseline:count_if(.baseline),auth:count_if(.auth),wrong:count_if(.wrong),
   gains:count_if((.baseline|not) and .auth),losses:count_if(.baseline and (.auth|not))};
def coverage:
  {bound_rows:length,stop:count_if(.terminal=="stop"),continuation:count_if(.terminal=="home"),
   passing_home:count_if(.class=="passing_home"),
   reached_in_without_original_entry:count_if(.class=="reached_in_without_original_entry"),
   exhausted_after_physical_period:count_if(.class=="exhausted_after_physical_period"),
   wrong_same_token:count_if(.wrong.event.status=="wrong_address"),
   authenticated:count_if(.auth.event.status=="authenticated"),
   paired_auth_wrong:count_if(.auth.event.status=="authenticated" and .wrong.event.status=="wrong_address"),
   native_eos_preserved:count_if(.auth.event.status=="native_eos"),
   stop_baseline_exact:count_if(.terminal=="stop" and .baseline.physical_exact),
   stop_auth_regressions:count_if(.terminal=="stop" and .baseline.physical_exact and (.auth.physical_exact|not)),
   stop_transitions_changed:count_if(.terminal=="stop" and .auth.event.applied),
   passing_home_auth_regressions:count_if(.class=="passing_home" and (.auth.physical_exact|not))};
at("first") as $first | at("returned") as $returned |
{rows:length,ordinary_exact:count_if(.ordinary_exact), first:($first|grouping), returned:($returned|grouping),
 coverage:{first:($first|coverage),returned:($returned|coverage)},
 matched_pairs:{first:{terminal:($first|paired("terminal_pair")),order:($first|paired("order_pair"))},
                returned:{terminal:($returned|paired("terminal_pair")),order:($returned|paired("order_pair"))}}}
