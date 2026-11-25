def require($ok; $context): if $ok then . else error($context) end;
def adjustment($before; $after):
  ($before|map(select(.exact)|.id)) as $old | ($after|map(select(.exact)|.id)) as $new |
  {gained:($new-$old),lost:($old-$new)};
def count($rows; passes): [$rows[] | select(passes)] | length;
def attempts($rows):
  {steps:([$rows[].steps]|add // 0), exact:count($rows;.exact),
   home_opening:count($rows;any(.units[]; .role == "home" and .prefix)),
   home_entries:count($rows;any(.units[]; .role == "home" and .prefix and .entry_from_source)),
   home_through_period:count($rows;any(.units[]; .role == "home" and .prefix and .through_period)),
   first_home:([$rows[].units | map(select(.role == "home")) | first] | {
     prefix:count(.;.prefix), entry:count(.;.prefix and .entry_from_source), through_period:count(.;.prefix and .through_period),
     equal_id_wrong_address:count(.;.equal_id_wrong_address), used_equal_id_rival:count(.;.used_rival),
     events:([.[] | .entry_event | select(.!=null) | {decision,reason}] | group_by(.) | map({event:.[0],count:length}))}),
   equal_id_injections:([$rows[].events[] | select(.entry.reason == "address_mismatch"
      and .entry.proposed.source == .entry.rival.source
      and .entry.proposed.token == .entry.candidate.token)] | {
        attempted:length, same_token_fallback:count(.;.actual.token == .entry.candidate.token),
        fallback_at_expected_address:count(.;.actual.source == .entry.expected),
        fallback_at_rival:count(.;.actual.source == .entry.rival.source)}),
   opening_replay:([$rows[].events[] | select(.replay != null)] | {
     replayed:count(.;.replay.action == "replayed"), already_native:count(.;.replay.action == "native"),
     refused:count(.;.replay.action == "refused"), native_stop:count(.;.replay.reason == "native_stop"),
     replayed_after_different_history:count(.;.replay.action == "replayed" and (.same_live_history|not))}),
   first_wrong_offsets:([$rows[].first_wrong.offset | select(.!=null)]|group_by(.)|map({offset:.[0],count:length})),
   by_stop:([$rows[].stop]|group_by(.)|map({stop:.[0],count:length}))};
def classify($arm; $base):
  $arm.cases as $cases |
  require(($cases|map(.id)) == ($base.cases|map(.id)); "case order mismatch") |
  {case_count:($cases|length), reached:count($cases;.reached), retries:count($cases;.retry),
   intact_history:count(([range(0;$cases|length) as $i | [$cases[$i],$base.cases[$i]]]);
     .[0].reached and .[1].reached and .[0].history == .[1].history),
   true_first_job_stop_opportunities:[$cases[]|select(.true_first_job_stop_opportunity)|.id],
   true_first_job_stops_with_physical_release:[$cases[]|select(.true_first_job_stop_with_physical_release)|.id],
   true_first_job_stops_overwritten:[$cases[]|select(.true_first_job_stop_overwritten)|.id],
   baseline_true_first_job_stops_lost:[range(0;$cases|length) as $i |
     select($base.cases[$i].true_first_job_stop_opportunity and ($cases[$i].retained.exact|not)) | $cases[$i].id],
   first:attempts($cases|map(.first)),retained:attempts($cases|map(.retained)),
   retry_vs_first:adjustment(($cases|map({id,exact:.first.exact})); ($cases|map({id,exact:.retained.exact}))),
   first_vs_baseline:adjustment(($base.cases|map({id,exact:.first.exact})); ($cases|map({id,exact:.first.exact}))),
   retained_vs_baseline:adjustment(($base.cases|map({id,exact:.retained.exact})); ($cases|map({id,exact:.retained.exact}))),
   first_pairs:count($arm.pairs;.first),retained_pairs:count($arm.pairs;.retained),
   retry_pairs_vs_first:adjustment(($arm.pairs|map({id:.pair,exact:.first}));($arm.pairs|map({id:.pair,exact:.retained}))),
   first_pairs_vs_baseline:adjustment(($base.pairs|map({id:.pair,exact:.first}));($arm.pairs|map({id:.pair,exact:.first}))),
   retained_pairs_vs_baseline:adjustment(($base.pairs|map({id:.pair,exact:.retained}));($arm.pairs|map({id:.pair,exact:.retained})))};

{baseline:$baseline[0],entry:$entry[0],opener:$opener[0],both:$both[0],wrong_entry:$wrong_entry[0],wrong_opener:$wrong_opener[0]}
| with_entries(.value |= classify(.; $baseline[0]))
