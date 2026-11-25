def n($rows; test): [$rows[] | select(test)] | length;
def status($result):
  {issued:($result.cases|length), retried:n($result.cases;.retry),
   exact_first:n($result.cases;.first.exact), exact_retained:n($result.cases;.retained.exact),
   exact_first_pairs:n($result.pairs;.first), exact_retained_pairs:n($result.pairs;.retained),
   first_job_stops:n($result.cases;.true_first_job_stop_opportunity),
   first_job_stops_overwritten:n($result.cases;.true_first_job_stop_overwritten),
   saved_checkpoints:n($result.cases;.checkpoint!=null),
   physically_complete_home_first:n($result.cases;
     any(.first.units[]; .role=="home" and .prefix and .through_period)),
   physically_complete_home_retained:n($result.cases;
     any(.retained.units[]; .role=="home" and .prefix and .through_period))};

$conditional[0] as $old | $revised[0] as $new |
if ($old.cases|map(.id)) != ($new.cases|map(.id)) or ($old.pairs|map(.pair)) != ($new.pairs|map(.pair))
then error("conditional and revised runs have different issued cases") else . end |
[range(0; $new.cases|length) as $i | {before:$old.cases[$i],after:$new.cases[$i]}] as $cases |
[range(0; $new.pairs|length) as $i | {before:$old.pairs[$i],after:$new.pairs[$i]}] as $pairs |
{conditional:status($old),revised:status($new),
 same_actual_history:n($cases;.before.history==.after.history), same_first_tokens:n($cases;.before.first.ids==.after.first.ids),
 same_retained_tokens:n($cases;.before.retained.ids==.after.retained.ids),
 regained_retained_replies:[$cases[]|select((.before.retained.exact|not) and .after.retained.exact)|.after.id],
 lost_retained_replies:[$cases[]|select(.before.retained.exact and (.after.retained.exact|not))|.after.id],
 regained_retained_pairs:[$pairs[]|select((.before.retained|not) and .after.retained)|.after.pair],
 lost_retained_pairs:[$pairs[]|select(.before.retained and (.after.retained|not))|.after.pair]}
