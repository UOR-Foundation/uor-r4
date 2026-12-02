def join_arm($file): $file[0]|INDEX(.id);
def bare: del(.assistant_successor,.job_evidence);
def n(f): map(select(f))|length;
(join_arm($a)) as $a|(join_arm($b)) as $b|(join_arm($ab)) as $ab|(join_arm($aw)) as $aw|(join_arm($bw)) as $bw|
map(. as $n|[$n,$a[.id],$b[.id],$ab[.id],$aw[.id],$bw[.id]] as $all|
 if any($all[];.==null) then error("missing arm "+.id) else . end |
 {id,target:(.baseline.passes[0].job_open.status=="latched"),
  same_tape_reader:($all|map([.prompt,.home_locator])|unique|length==1),
  evidence_only_emissions:($n.baseline.passes[0].steps==$b[.id].baseline.passes[0].steps),
  evidence_given_next_emissions:($a[.id].baseline.passes[0].steps==$ab[.id].baseline.passes[0].steps),
  a_wrong_native:([$n,$aw[.id]]|map([.baseline.passes[]|bare])|unique|length==1),
  b_wrong_native:([$n,$bw[.id]]|map([.baseline.passes[]|bare])|unique|length==1),
  common_serialized_attempts_on_untargeted:($all|map(.baseline)|unique|length==1),
  no_offer_on_retry:all($all[];.baseline.passes[1].assistant_successor==null and .baseline.passes[1].job_evidence==null),
  retry_rule_ok:all($all[]; .baseline.empty_read_retry==.baseline.passes[0].unresolved_missed),
  attempt_counts:($all|map(.baseline.passes|length))}) |
 {rows:length,same_tape_reader:n(.same_tape_reader),evidence_only_same_steps:n(.evidence_only_emissions),
 combined_vs_next_same_steps:n(.evidence_given_next_emissions),wrong_next_native_without_receipt:n(.a_wrong_native),
 wrong_evidence_native_without_receipt:n(.b_wrong_native),untargeted_rows:n(.target|not),
 untargeted_all_identical:n((.target|not) and .common_serialized_attempts_on_untargeted),no_offer_on_retry:n(.no_offer_on_retry),
 fixed_retry_predicate:n(.retry_rule_ok),attempt_counts:(group_by(.attempt_counts)|map({value:.[0].attempt_counts,rows:length}))}
