# Later evidence may resolve an earlier read. Compare the physical miss events
# at the same boundary separately from the disposition at return.
def ledger($pass;$k): [$pass.miss_events[]|select(.index<$k)|del(.resolution)];
($match[0]|INDEX(.id)) as $m|($persist[0]|INDEX(.id)) as $p|
[.[]|.id as $id|.baseline.passes[1] as $w|$w.preemit.index as $k|
 {prior_only:all($w.miss_events[];.index<$k),
  equal:(ledger($w;$k)==ledger($m[$id].baseline.passes[1];$k) and ledger($w;$k)==ledger($p[$id].baseline.passes[1];$k)),
  actual_misses:($w.miss_events|length),unresolved:([$w.miss_events[]|select(.resolution=="unresolved")]|length),
  causes:$w.mismatch_retry.causes, retried:$w.mismatch_retry.retry}]|
{rows:length,all_misses_precede_refusal:map(select(.prior_only))|length,
 matching_physical_events:map(select(.equal))|length,events:map(.actual_misses)|add,
 unresolved_events:map(.unresolved)|add,rows_with_unresolved:map(select(.unresolved>0))|length,
 final_causes:(group_by(.causes)|map({causes:.[0].causes,n:length})),third_attempt:map(select(.retried))|length}
