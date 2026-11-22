def disjoint($prior;$current):
  ($prior|unique|length)+($current|unique|length)==(($prior+$current)|unique|length);
($old[0]+$supplementary[0]+$precursor[0]) as $history |
($history|map(.job_value,.home_value)) as $historical_values |
{rows:length, prior_rows:($history|length),
  disjoint_ids:disjoint(($history|map(.id));map(.id)),
  disjoint_transcripts:disjoint(($history|map(.turns));map(.turns)),
  disjoint_values:disjoint($historical_values;map(.job_value,.home_value))} |
if .rows==$expected and .disjoint_ids and .disjoint_transcripts and .disjoint_values then . else error("capture overlap") end
