def n(f):map(select(f))|length;
def hist(f):group_by(f)|map({value:(.[0]|f),n:length});
def totals:
 {rows:length,target:n(.target),first:n(.attempts[0].original_exact),first_literal:n(.attempts[0].literal_exact),second:n(.retry and .attempts[1].original_exact),
  returned:n(.attempts[-1].original_exact),returned_literal:n(.attempts[-1].literal_exact),retries:n(.retry),reasons:hist(.reason),
  rescued_by_retry:n(.retry and (.attempts[0].original_exact|not) and .attempts[1].original_exact),exact_discard:n(.retry and .attempts[0].original_exact),
  retained_inexact:n((.retry|not) and (.attempts[0].original_exact|not)),independent_fallback:n(.independent_fallback),exhaustion:n(.exhaustion),
  real_cap:n(.real_cap),eos_at_cap:n(.eos_at_cap),first_steps:(map(.first_steps)|add//0),second_steps:(map(.second_steps)|add//0),
  total_steps:(map(.total_steps)|add//0),first_ends:hist(.attempts[0].terminal),returned_ends:hist(.attempts[-1].terminal),
  first_bad_kind:hist(.attempts[0].error_kind),returned_bad_kind:hist(.attempts[-1].error_kind),first_bad_index:hist(.attempts[0].literal_first_wrong.index),
  first_missing:hist(.attempts[0].first_missing.index),remaining_events:(map(.outstanding|length)|add//0),resolved:(map(.period_resolved|length)|add//0),
  paired_both_returned:(group_by(.pair)|n(length==2 and all(.[];.attempts[-1].original_exact)))};
def changes($i):{rescued:n((.[0].attempts[$i].original_exact|not) and .[1].attempts[$i].original_exact),
 regressed:n(.[0].attempts[$i].original_exact and (.[1].attempts[$i].original_exact|not)),preserved:n(.[0].attempts[$i].original_exact and .[1].attempts[$i].original_exact)};
[inputs|{key:(input_filename|split("/")|last|rtrimstr(".rows.json")),value:.}]|from_entries as $a|
{overall:($a|map_values(totals)),target:($a|map_values(map(select(.target))|totals)),
 paired:(["clean","wrong","cap"]|map(. as $factor|$a[$factor+"-extra"]|INDEX(.id) as $peer|
  [$a[$factor+"-gated"][]|[.,$peer[.id]]]|{factor:$factor,first:changes(0),returned:changes(-1),added_retries:n((.[0].retry|not) and .[1].retry),
  removed_retries:n(.[0].retry and (.[1].retry|not)),extra_steps:(map(.[1].total_steps-.[0].total_steps)|add)})),
 target_by_post_home:($a|map_values(map(select(.target))|group_by(.post_home_clean_token)|map({token:.[0].post_home_clean_token,counts:totals}))),
 by_stop_repeat:($a|map_values(group_by([.terminal,.owed])|map({terminal:.[0].terminal,owed:.[0].owed,counts:totals}))),
 witnesses:($a|map_values(group_by([.target,.attempts[0].terminal,.attempts[-1].terminal,.reason,.eos_at_cap])|map(.[0])))}
