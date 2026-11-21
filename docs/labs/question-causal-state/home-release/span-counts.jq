def counts: group_by(.) | map({key:.[0],value:length}) | from_entries;
[.[].baseline.passes[]] as $p
| [$p[]|select(.discarded|not)] as $retained
| {
  rows:length,
  passes:($p|length),
  retained_entered:([$retained[]|select(.home_span.events|length>0)]|length),
  retained_stop:([$retained[].home_span.stop]|counts),
  retained_terminal:([$retained[].terminal]|counts),
  retained_period:([$retained[]|select(.home_span.period_index!=null)]|length),
  retained_period_owned:([$retained[]|select(.home_span.period_index!=null and (.home_span.events[-1].source_matches == true))]|length),
  retained_release:([$retained[].home_release_lookup | select(.!=null) | .outcome]|counts),
  retained_release_eos:([$retained[] | select(.home_release_lookup!=null) | . as $pass | $pass.steps[$pass.home_release_lookup.index].emitted | select(.==1)]|length)
}
