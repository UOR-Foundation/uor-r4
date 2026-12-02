# Descriptive conditioning on observed origin locations. All opportunities stay in the table.
def n(f): map(select(f))|length;
def extract:
 . as $r |
 [.values[] as $at | .memory[]|select(.[0]==$at)] as $v |
 ($v[.target]) as $target | ($v[1-.target]) as $partner |
 {pair,template,ask,order,assignment,arm,
  two_writes:($v[0][6]==.ends[0] and $v[1][6]==.ends[1]),
  right_query:(.events[-1][4]==.ends[2]),
  coded_both:($v[0][6]>=0 and $v[1][6]>=0),
  entries_coded:(.write_codes|n(.!=null)),
  full:(.memory|all(.[];.[0]==$target[0] or .[3]<$target[3])),
  prefers:($target[3]>$partner[3]),margin:($target[3]-$partner[3]),
  correct_first:(.generated[0]==.expected_id),correct_stop:.strict,
  correct_mass:($target[4]>0),correct_vote:($target[5]>0), gate_up:(.copy_gate>0), natural_eos:(.stop=="eos"),
  eos_first:(.generated[0]==.eos_id),
  wrong_eos:(.generated[0]!=.expected_id and .stop=="eos"),off_target:((.memory|n(.[6]>=0))-($v|n(.[6]>=0)))};
def totals: {rows:length,strict_full:n(.full),preferred:n(.prefers),sparse_positive:n(.correct_mass),
   effective_vote_positive:n(.correct_vote),nonzero_copy_gate:n(.gate_up),correct_first:n(.correct_first),
   exact_answer_eos:n(.correct_stop),natural_eos:n(.natural_eos),empty_eos:n(.eos_first),
   only_two_stamped:n(.off_target==0 and .coded_both),both_values_stamped:n(.coded_both),
   off_target_stamps:(map(.off_target)|add)};
[inputs|extract] | group_by(.arm) | map({
 arm:.[0].arm,overall:totals,
 origins:(group_by([.two_writes,.right_query])|map({both_write_origins_exact:.[0].two_writes,query_origin_exact:.[0].right_query}+totals)),
 by_form:(group_by(.template)|map({template:.[0].template,both_write_origins_exact:n(.two_writes),query_origin_exact:n(.right_query),all_three_exact:n(.two_writes and .right_query)}+totals))
})
