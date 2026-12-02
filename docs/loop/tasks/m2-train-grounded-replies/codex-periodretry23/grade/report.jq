def n(f):map(select(f))|length;
def hist(f):group_by(f)|map({value:(.[0]|f),n:length});
def totals:
 {rows:length,target:n(.target),physically_qualified:n(.qualified),gate:hist(.period_evidence.status),job:hist(.job_evidence.status),first:n(.attempts[0].original_exact),
   first_literal:n(.attempts[0].literal_exact),second:n(.retry and .attempts[1].original_exact),returned:n(.attempts[-1].original_exact),returned_literal:n(.attempts[-1].literal_exact),
   retries:n(.retry),rescued_by_retry:n(.retry and (.attempts[0].original_exact|not) and .attempts[1].original_exact),
   exact_discard:n(.retry and .attempts[0].original_exact),false_accept:n((.retry|not) and (.attempts[0].original_exact|not)),
   first_steps:(map(.first_steps)|add//0),second_steps:(map(.second_steps)|add//0),total_steps:(map(.total_steps)|add//0),
   full_original_home:n(.attempts[0].home.entire_home),first_bad_text:hist(.attempts[0].literal_first_wrong.index),first_bad_address:hist(.attempts[0].first_address.index),
   eligible_events:(map(.eligible_events|length)|add//0),remaining_events:(map(.outstanding|length)|add//0),
   resolved_events:(map(.job_evidence.resolved_ordinals|length)|add//0),
   both_returns_exact:(group_by(.pair)|n(length==2 and all(.[];.attempts[-1].original_exact)))};
def change($i):{rescued:n((.[0].attempts[$i].original_exact|not) and .[1].attempts[$i].original_exact),
  regressed:n(.[0].attempts[$i].original_exact and (.[1].attempts[$i].original_exact|not)),
  preserved:n(.[0].attempts[$i].original_exact and .[1].attempts[$i].original_exact)};
[inputs|{key:(input_filename|split("/")|last|rtrimstr(".rows.json")),value:.}]|from_entries as $a|
{overall:($a|map_values(totals)),target:($a|map_values(map(select(.target))|totals)),
 paired:([["native","job"],["native","gated"],["job","gated"],["native-wrong","job-wrong"],["native-wrong","gated-wrong"],["job-wrong","gated-wrong"],["native","gated-home-rival"],["gated","gated-home-rival"]]
 |map(. as [$from,$to]|($a[$to]|INDEX(.id)) as $peer|[$a[$from][]|[.,$peer[.id]]]|
 {from:$from,to:$to,first:change(0),returned:change(-1),added_retries:n((.[0].retry|not) and .[1].retry),
  removed_retries:n(.[0].retry and (.[1].retry|not)),steps_saved:(map(.[0].total_steps-.[1].total_steps)|add)})),
 cells:($a|map_values(group_by([.fact,.wording,.owed,.terminal,.competitor])|map({cell:(.[0]|[.fact,.wording,.owed,.terminal,.competitor]),
  retries:n(.retry),first:n(.attempts[0].original_exact),returned:n(.attempts[-1].original_exact),steps:(map(.total_steps)|add)}))),
 witnesses:($a|map_values(map(select(.target))|group_by([.period_evidence.status,.retry,.attempts[-1].original_exact])|map(.[0])))}
