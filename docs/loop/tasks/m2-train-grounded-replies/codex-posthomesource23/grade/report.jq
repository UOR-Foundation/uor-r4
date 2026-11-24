def n(f):map(select(f))|length;
def hist(f):group_by(f)|map({value:(.[0]|f),n:length});
def totals:
 {rows:length,targets:n(.target),faults:n(.fault.status=="applied"),
  first:n(.attempts[0].original_exact),first_literal:n(.attempts[0].literal_exact),second:n(.retry and .attempts[1].original_exact),
  returned:n(.attempts[-1].original_exact),returned_literal:n(.attempts[-1].literal_exact),retries:n(.retry),
  rescued_by_retry:n(.retry and (.attempts[0].original_exact|not) and .attempts[1].original_exact),
  exact_discard:n(.retry and .attempts[0].original_exact),retained_inexact:n((.retry|not) and (.attempts[0].original_exact|not)),
  first_steps:(map(.first_steps)|add//0),second_steps:(map(.second_steps)|add//0),total_steps:(map(.total_steps)|add//0),
  events:(map(.outstanding|length)|add//0),early_cleared:(map(.job_evidence.resolved_ordinals|length)|add//0),
  rows_with_late:n((.late|length)>0),late_events:(map(.late|length)|add//0),
  rows_with_new_late:n(.first_new_late!=null),strictly_later_events:([.[]|.late[]|select(.strictly_after_fault)]|length),
  first_new_late_kind:hist(if .first_new_late==null then null else (.first_new_late|[.ordinal,.index,.form]) end),
  first_bad_text:hist(.attempts[0].literal_first_wrong.index),first_bad_original:hist(.attempts[0].first_address.index),source_divergence:hist(.first_source_divergence.index),
  first_terminals:hist(.attempts[0].terminal),returned_terminals:hist(.attempts[-1].terminal),exhausted_next:n(.target and .attempts[0].terminal=="exhausted" and .attempts[0].exhaustion.index==.fault_index+1),pairs_both_returned:(group_by(.pair)|n(length==2 and all(.[];.attempts[-1].original_exact)))};
def changes($i):{rescued:n((.[0].attempts[$i].original_exact|not) and .[1].attempts[$i].original_exact),
  regressed:n(.[0].attempts[$i].original_exact and (.[1].attempts[$i].original_exact|not)),preserved:n(.[0].attempts[$i].original_exact and .[1].attempts[$i].original_exact)};
[inputs|{key:(input_filename|split("/")|last|rtrimstr(".rows.json")),value:.}]|from_entries as $a|
{overall:($a|map_values(totals)),target:($a|map_values(map(select(.target))|totals)),
 target_by_actual_next:($a|map_values(map(select(.target))|group_by([.clean_next_kind,.clean_next.emitted])|
  map({clean_next_kind:.[0].clean_next_kind,token:.[0].clean_next.emitted,counts:totals}))),
 target_by_terminal:($a|map_values(map(select(.target))|group_by([.terminal,.owed])|map({terminal:.[0].terminal,owed:.[0].owed,counts:totals}))),
 target_late_outcomes:($a|map_values(map(select(.target))|group_by([.clean_next_kind,.first_new_late!=null,.retry,.attempts[-1].original_exact])|
  map({kind:.[0].clean_next_kind,has_late:(.[0].first_new_late!=null),retry:.[0].retry,exact_return:.[0].attempts[-1].original_exact,rows:length}))),
 paired:([["native","gated"],["native","wrong-native"],["gated","wrong-gated"],["wrong-native","wrong-gated"]]|map(. as [$b,$c]|($a[$c]|INDEX(.id)) as $peer|
  [$a[$b][]|[.,$peer[.id]]]|{from:$b,to:$c,first:changes(0),returned:changes(-1),added_retries:n((.[0].retry|not) and .[1].retry),removed_retries:n(.[0].retry and (.[1].retry|not)),steps_saved:(map(.[0].total_steps-.[1].total_steps)|add)})),
 witnesses:($a|map_values(map(select(.target))|group_by([.clean_next.emitted,.retry,.attempts[-1].original_exact])|map(.[0])))}
