[
  .[] | .baseline.passes[] | select(.role_handoff.key_recovery.status=="consumed") |
  {discarded, terminal, length:(.reply|length), exhaustion,
   exhausted_at_next_index:(.exhaustion.index==(.reply|length)),
   unresolved_missed, second_job_entry:(.role_handoff.job_entry!=null)}
] |
group_by([.discarded,.terminal]) |
map({discarded:.[0].discarded, terminal:.[0].terminal, rows:length,
  at_next_index:map(select(.exhausted_at_next_index))|length,
  unresolved:map(select(.unresolved_missed))|length,
  second_job_entry:map(select(.second_job_entry))|length,
  lengths:(group_by(.length)|map({length:.[0].length,rows:length}))})
