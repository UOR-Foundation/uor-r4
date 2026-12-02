def n(f):map(select(f))|length;
def hist(f):group_by(f)|map({value:(.[0]|f),n:length});
def attempts:
 {rows:length,emitted_eos:n(.emitted_eos),literal:n(.literal_exact),original:n(.original_exact),prior_original:n(.prior_original_exact),
  triplet_from_assistant:n(.triplet_from_assistant),triplet_emitted:n(.triplet_emitted),
  next_source:hist(.home.next.classification),entire_home:n(.home.entire_home),entire_home_carried:n(.home.entire_home and .home.contiguous_cursors),
  prefix_through_period:n(.home.prefix_through_period),first_visible:hist(.literal_first_wrong.index),first_address:hist(.first_address.index),first_either:hist(.first_either.index)};
def totals:
 {rows:length,targets:n(.target),offer:hist(.span.status),released:n(.span.released),first:(map(.attempts[0])|attempts),
  second:([.[]|.attempts[1]|select(.!=null)]|attempts),returned:(map(.attempts[-1])|attempts),retries:n(.retry),
  discarded_exact:n(.retry and .attempts[0].original_exact),retained_inexact:n((.retry|not) and (.attempts[0].original_exact|not)),
  outstanding_events:(map(.outstanding|length)|add),pairs_both_returned_exact:(group_by(.pair)|n(length==2 and all(.[];.attempts[-1].original_exact)))};
def changes($i):
 {rescued:n((.[0].attempts[$i].original_exact|not) and .[1].attempts[$i].original_exact),
  regressed:n(.[0].attempts[$i].original_exact and (.[1].attempts[$i].original_exact|not)),
  preserved:n(.[0].attempts[$i].original_exact and .[1].attempts[$i].original_exact)};
[inputs | {key:(input_filename|split("/")|last|rtrimstr(".rows.json")),value:.}]|from_entries as $a |
{overall:($a|map_values(totals)),target:($a|map_values(map(select(.target))|totals)),
 paired:(["span","wrong"]|map(. as $arm|($a[$arm]|INDEX(.id)) as $other |
  [$a.native[]|[.,$other[.id]]]|
  {to:$arm,first:changes(0),returned:changes(-1),added_retries:n((.[0].retry|not) and .[1].retry),removed_retries:n(.[0].retry and (.[1].retry|not))})),
 cells:($a|map_values(group_by([.fact,.wording,.owed,.terminal,.competitor])|map({cell:(.[0]|[.fact,.wording,.owed,.terminal,.competitor]),
   target:n(.target),first:n(.attempts[0].original_exact),returned:n(.attempts[-1].original_exact),retries:n(.retry)}))),
 witnesses:($a|map_values(map(select(.target))|group_by([.attempts[0].home.next.classification,.retry,.attempts[-1].original_exact])|map(.[0])))}
