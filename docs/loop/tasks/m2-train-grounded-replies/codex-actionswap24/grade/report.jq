def n(f):map(select(f))|length;
def hist(f):group_by(f)|map({value:(.[0]|f),n:length});
def totals:
 {rows:length,applied:n(.swap!=null),actual:hist(.actual),wrong:n(.wrong),unclassifiable:n(.actual==null),observed:hist(.observer_class),
  tp:n(.wrong and .observer_class=="mismatch"),fn:n(.wrong and .observer_class=="match"),fp:n((.wrong|not) and .actual!=null and .observer_class=="mismatch"),
  tn:n((.wrong|not) and .actual!=null and .observer_class=="match"),unknown_on_wrong:n(.wrong and (.observer_class|IN("match","mismatch")|not)),
  original_first:n(.attempts[0].original_exact),original_returned:n(.attempts[-1].original_exact),first_literal:n(.attempts[0].literal_exact),returned_literal:n(.attempts[-1].literal_exact),
  partner_first:n(.attempts[0].partner_original_exact),partner_returned:n(.attempts[-1].partner_original_exact),partner_literal:n(.attempts[0].partner_literal_exact),
  eos_first:n(.attempts[0].emitted_eos),eos_returned:n(.attempts[-1].emitted_eos),retries:n(.retry),discarded:n(.attempts[0].discarded),
  returned_corrected:n(.retry and (.attempts[0].original_exact|not) and .attempts[-1].original_exact),
  retained_inexact:n((.retry|not) and (.attempts[-1].original_exact|not)),reasons:hist(.reason),
  first_wrong:hist(.attempts[0].literal_first_wrong.index),first_wrong_at_decision:n(.attempts[0].literal_first_wrong.index==.decision),
  first_steps:(map(.first_steps)|add//0),second_steps:(map(.second_steps)|add//0),total_steps:(map(.total_steps)|add//0),
  unresolved:(map(.remaining|length)|add//0),
  both_original_returns:(group_by(.pair)|n(length==2 and all(.[];.attempts[-1].original_exact))),
  both_partner_returns:(group_by(.pair)|n(length==2 and all(.[];.attempts[-1].partner_original_exact)))};
[inputs|{key:(input_filename|split("/")|last|rtrimstr(".rows.json")),value:.}]|from_entries as $a|
{overall:($a|map_values(totals)),by_direction:($a|map_values(group_by(.terminal)|map({original:.[0].terminal,counts:totals}))),
 by_direction_owed:($a|map_values(group_by([.terminal,.owed])|map({original:.[0].terminal,owed:.[0].owed,counts:totals}))),
 native_evidence:($a|map_values(group_by([.native_status,.reason])|map({status:.[0].native_status,reason:.[0].reason,rows:length}))),
 witnesses:($a|map_values(group_by([.terminal,.owed,.actual,.observer_class,.retry])|map(.[0])))}
