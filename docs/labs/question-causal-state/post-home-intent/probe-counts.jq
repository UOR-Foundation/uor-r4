def counts: group_by(.) | map({key:.[0],value:length}) | from_entries;
[.[].baseline.passes[]] as $passes
| [$passes[] | select(.discarded|not)] as $retained
| [$retained[] | select(.post_home_probe!=null)] as $p
| {
  rows:length,
  passes:($passes|length),
  retained_lookups:($p|length),
  retained_outcomes:([$p[].home_release_lookup.outcome]|counts),
  retained_raw_winners:([$p[].home_release_lookup.winner.form|select(.!=null)|tostring]|counts),
  retained_eos:([$p[] | .home_release_lookup.index as $i | .steps[$i].emitted | select(.==1)]|length),
  retained_native_job_anchors:([$p[] | select(.post_home_probe.job_anchor.same_native_opener)]|length),
  retained_native_job_winner:([$p[] | select(.home_release_lookup.winner.form==1223)]|length),
  retained_placements:([$p[].post_home_probe.placements[]|(.form|tostring)+"/"+.status]|counts),
  retained_reorders:([$p[].post_home_probe|select(.reordered)]|length),
  retained_terminal:([$retained[].terminal]|counts)
}
