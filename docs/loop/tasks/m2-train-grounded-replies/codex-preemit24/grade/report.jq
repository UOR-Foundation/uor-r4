def n(f):map(select(f))|length;
def hist(f):group_by(f)|map({value:(.[0]|f),n:length});
def summary:
 {n:length,original:n(.original_exact),partner:n(.partner_original_exact),orig_literal:n(.literal_exact),partner_literal:n(.partner_literal_exact),
 eos:n(.emitted_eos),abstained:n(.terminal=="preemit_abstained"),wrong_complete:n(.emitted_eos and (.original_exact|not)),
 other_incomplete:n((.emitted_eos|not) and .terminal!="preemit_abstained"),checks:hist(.check),causes:hist(.causes),selection:hist(.preemit.status),
 first_wrong_emitted:hist(.wrong_emitted.index),last_wrong_emitted:hist(.last_wrong_emitted.index),missing_original:hist(.missing_original.index),
 missing_partner:hist(.missing_partner.index),first_address:hist(.first_address.index),unresolved:(map(.remaining|length)|add//0)};
def totals:
 {rows:length,first:(map(.attempts[0])|summary),second:([.[]|.attempts[1]|select(.!=null)]|summary),returned:(map(.attempts[-1])|summary),
 retries:n(.retry),recovered:n(.retry and (.attempts[0].original_exact|not) and .attempts[-1].original_exact),
 exact_fallback_trace:n(.suffix_oracle),first_steps:(map(.first_steps)|add//0),second_steps:(map(.second_steps)|add//0),total_steps:(map(.total_steps)|add//0),
 pairs_both_original:(group_by(.pair)|n(length==2 and all(.[];.attempts[-1].original_exact))),pairs_both_partner:(group_by(.pair)|n(length==2 and all(.[];.attempts[-1].partner_original_exact)))};
[inputs|{key:(input_filename|split("/")|last|rtrimstr(".rows.json")),value:.}]|from_entries as $a|
{overall:($a|map_values(totals)),by_site:($a|map_values(group_by([.terminal,.owed])|map({requested:.[0].terminal,owed:.[0].owed,counts:totals}))),
 paired:([["persistent","verified"],["verified","matching"],["matching","wrong"]]|map(. as [$old,$new]|($a[$new]|INDEX(.id)) as $idx|
    [$a[$old][]|[.,$idx[.id]]]|{from:$old,to:$new,original_rescued:n((.[0].attempts[-1].original_exact|not) and .[1].attempts[-1].original_exact),
     original_lost:n(.[0].attempts[-1].original_exact and (.[1].attempts[-1].original_exact|not)),steps_delta:(map(.[1].total_steps-.[0].total_steps)|add)})),
 witnesses:($a|map_values(group_by([.terminal,.owed,.attempts[-1].check,.attempts[-1].terminal])|map(.[0])))}
