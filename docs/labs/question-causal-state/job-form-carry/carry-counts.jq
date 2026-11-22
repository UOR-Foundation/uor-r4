def counts: group_by(.) | map({key:.[0],value:length}) | from_entries;
[.[].baseline.passes[]] as $passes
| [$passes[] | select(.discarded|not)] as $retained
| [$retained[] | select(.job_carry != null)] as $p
| [$passes[] | select(.discarded and .job_carry != null)] as $discarded
| {
  rows:length,
  passes:($passes|length),
  retained_anchors:($p|length),
  retained_first_lookup:([$p[].job_carry.decisions[0].lookup.outcome|select(.!=null)]|counts),
  retained_first_winner:([$p[].job_carry.decisions[0].lookup.winner.form|select(.!=null)|tostring]|counts),
  retained_first_token:([$p[].job_carry.decisions[0].emitted_token|select(.!=null)|tostring]|counts),
  retained_first_sourced:([$p[].job_carry.decisions[0]|select(.emitted_source!=null)]|length),
  retained_carry_end:([$p[].job_carry.end.reason]|counts),
  retained_restored:([$p[].job_carry.restore_lookup|select(.!=null)]|length),
  discarded_anchors:($discarded|length),
  discarded_first_lookup:([$discarded[].job_carry.decisions[0].lookup.outcome|select(.!=null)]|counts),
  discarded_first_winner:([$discarded[].job_carry.decisions[0].lookup.winner.form|select(.!=null)|tostring]|counts),
  discarded_first_token:([$discarded[].job_carry.decisions[0].emitted_token|select(.!=null)|tostring]|counts),
  discarded_first_sourced:([$discarded[].job_carry.decisions[0]|select(.emitted_source!=null)]|length),
  discarded_carry_end:([$discarded[].job_carry.end.reason]|counts),
  discarded_restored:([$discarded[].job_carry.restore_lookup|select(.!=null)]|length),
  retained_terminal:([$retained[].terminal]|counts)
}
