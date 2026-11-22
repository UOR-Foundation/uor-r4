def n(f):map(select(f))|length;
def paired($arm):
  group_by(.pair) |
  map(sort_by(.intent) |
    if length!=2 or map(.intent)!=["continue","stop"] then error("intent pairing") else . end |
    .[0].passes[0] as $cont | .[1].passes[0] as $stop |
    {arm:$arm,pair:.[0].pair,ending:.[0].ending,wording:.[0].wording,
     equal_short_turn:($cont.third_period.native_read.lexical_input.turn_tokens==$stop.third_period.native_read.lexical_input.turn_tokens),
     equal_open_turn:($cont.third_period.native_read.lexical_input.open_turn_tokens==$stop.third_period.native_read.lexical_input.open_turn_tokens),
     equal_effective_forms:($cont.third_period.native_read.effective_forms==$stop.third_period.native_read.effective_forms),
     equal_full_lookup_key:([$cont.third_period.original_lookup.history,$cont.third_period.original_lookup.ahead]==[$stop.third_period.original_lookup.history,$stop.third_period.original_lookup.ahead]),
     equal_ladder_keys:([$cont.third_period.native_read.ladder.rows[]?|[.key,.order]]==[$stop.third_period.native_read.ladder.rows[]?|[.key,.order]]),
     continue_correct:$cont.branch_exact,stop_correct:$stop.branch_exact,
     continue_token:$cont.target_step.emitted,stop_token:$stop.target_step.emitted}) |
  {pairs:length,equal_short_turn:n(.equal_short_turn),equal_open_turn:n(.equal_open_turn),
   equal_effective_forms:n(.equal_effective_forms),equal_full_lookup_key:n(.equal_full_lookup_key),
   equal_ladder_keys:n(.equal_ladder_keys),same_branch:n(.continue_token==.stop_token),
   both_branch_correct:n(.continue_correct and .stop_correct),rows:.};
{native:paired("native"),ordinary:($ordinary[0]|paired("ordinary"))}
