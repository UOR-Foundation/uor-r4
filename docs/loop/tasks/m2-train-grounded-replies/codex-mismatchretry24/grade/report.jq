def n(f): map(select(f))|length;
def hist(f):group_by(f)|map({value:(.[0]|f),n:length});
def attempts:
 {rows:length,eos:n(.emitted_eos),literal:n(.literal_exact),original:n(.original_exact),partner:n(.partner_original_exact),
  partner_literal:n(.partner_literal_exact),checks:hist(.check),swapped:n(.swapped),causes:hist(.causes),
  wrong_index:hist(.literal_first_wrong.index),first_address:hist(.first_address.index),partner_wrong:hist(.partner_first_wrong.index),
  persistent_misses:(map(.remaining|length)|add//0)};
def totals:
 {rows:length,first:(map(.attempts[0])|attempts),second:([.[]|.attempts[1]|select(.!=null)]|attempts),returned:(map(.attempts[-1])|attempts),
 retries:n(.retry),recovered:n(.retry and (.attempts[0].original_exact|not) and .attempts[1].original_exact),
 regressed_on_retry:n(.retry and .attempts[0].original_exact and (.attempts[1].original_exact|not)),false_accept:n((.retry|not) and (.attempts[0].original_exact|not)),
 still_wrong_after_budget:n(.retry and (.attempts[-1].original_exact|not)),second_mismatch:n(.retry and .attempts[1].check=="mismatch"),
 false_positive:n(.attempts[0].original_exact and .attempts[0].check=="mismatch"),oracle:n(.retry and .oracle_present),
 first_steps:(map(.first_steps)|add//0),second_steps:(map(.second_steps)|add//0),total_steps:(map(.total_steps)|add//0),
 both_original:(group_by(.pair)|n(length==2 and all(.[];.attempts[-1].original_exact))),both_partner:(group_by(.pair)|n(length==2 and all(.[];.attempts[-1].partner_original_exact)))};
[inputs|{key:(input_filename|split("/")|last|rtrimstr(".rows.json")),value:.}]|from_entries as $a|
{overall:($a|map_values(totals)),by_direction_owed:($a|map_values(group_by([.terminal,.owed])|map({original:.[0].terminal,owed:.[0].owed,counts:totals}))),
 paired:(["clean","transient","persistent"]|map(. as $f|($a[$f+"-on"]|INDEX(.id)) as $peer|
  [$a[$f+"-off"][]|[.,$peer[.id]]]|{factor:$f,added_retries:n((.[0].retry|not) and .[1].retry),rescued:n((.[0].attempts[-1].original_exact|not) and .[1].attempts[-1].original_exact),
  regressed:n(.[0].attempts[-1].original_exact and (.[1].attempts[-1].original_exact|not)),added_steps:(map(.[1].total_steps-.[0].total_steps)|add)})),
 witnesses:($a|map_values(group_by([.terminal,.owed,.attempts[-1].check,.retry])|map(.[0])))}
