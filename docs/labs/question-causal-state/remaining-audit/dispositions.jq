# Summarize the audited pass disposition without pooling discarded and retained replies.
INDEX($manifest[0][];.id) as $by_id |
[$audit[0].rows[] as $row |
  ("baseline","nothing","home") as $arm |
  $row.arms[$arm][] |
  {wording:$by_id[$row.id].wording,arm:$arm,discarded,attempted:(.lookup!=null),
   missed_before:.lookup.missed_before,home_already_present:.lookup.home_already_present,
   token:.emission.emitted,outcome:.lookup.outcome,
   qualified:([.lookup.rows[]?.entries[]?|select(.status=="qualified")]|length),
   present_rows:([.lookup.rows[]?|select(.present)]|length)}] |
group_by(.) | map(.[0]+{rows:length})
