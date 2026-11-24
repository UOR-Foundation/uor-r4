def n(f): map(select(f))|length;
def hist(f): group_by(f)|map({value:(.[0]|f),n:length});
def attempt:
 {n:length,eos:n(.emitted_eos),literal:n(.literal_exact),original:n(.original_exact),
  first_visible:hist(.literal_first_wrong.index),first_original_address:hist(.first_address.index),
  first_either:hist(.first_either.index),terminal:hist(.terminal)};
def totals:
 {rows:length,authenticated_openers:n(.job_opener_authenticated),copied_jobs:n(.job_copied),
  first_home_opportunity:n(.assistant_opportunity),duplicate:n(.duplicate),
  assistant_offer:hist(.assistant_offer.status),evidence_offer:hist(.evidence.status),
  eligible_misses:(map(.eligible_events|length)|add),resolved_misses:(map(.evidence.resolved_ordinals|length)|add),
  remaining_misses:(map(.outstanding|length)|add),remaining_by_index_form:([.[]|.miss_events[]|select(.resolution=="unresolved")]|hist([.index,.form])),
  resolved_by_index_form:([.[]|.miss_events[]|select(.resolution=="job_opener_alternative")]|hist([.index,.form])),
  first:(map(.attempts[0])|attempt),second:([.[]|.attempts[1]|select(.!=null)]|attempt),returned:(map(.attempts[-1])|attempt),
  retries:n(.retry),discarded_exact:n(.retry and .attempts[0].original_exact),
  retained_inexact:n((.retry|not) and (.attempts[0].original_exact|not)),
  accepted_evidence_on_inexact_first:n(.evidence.status=="accepted" and (.attempts[0].original_exact|not)),
  pairs_with_both_returned_exact:(group_by(.pair)|n(length==2 and all(.[];.attempts[-1].original_exact)))};
def changes($i):
 {rescued:n((.[0].attempts[$i].original_exact|not) and .[1].attempts[$i].original_exact),
  regressed:n(.[0].attempts[$i].original_exact and (.[1].attempts[$i].original_exact|not)),
  preserved:n(.[0].attempts[$i].original_exact and .[1].attempts[$i].original_exact)};
def contrast($a;$b): [$a[] as $x|[$x,$b[$x.id]]]|
 {first:changes(0),returned:changes(-1),removed_retries:n(.[0].retry and (.[1].retry|not)),
  added_retries:n((.[0].retry|not) and .[1].retry)};
[inputs|{key:(input_filename|split("/")|last|rtrimstr(".rows.json")),value:.}]|from_entries as $arms|
($arms|map_values(INDEX(.id))) as $idx |
{overall:($arms|map_values(totals)),
 paired:([["native","next"],["native","evidence"],["evidence","both"],["next","both"],["native","both"],["native","next-wrong"],["native","evidence-wrong"]]
 |map(. as [$a,$b]|{from:$a,to:$b,change:contrast($arms[$a];$idx[$b])})),
 by_wording:($arms|map_values(group_by(.wording)|map({wording:.[0].wording,counts:totals}))),
 by_factor_cell:($arms|map_values(group_by([.fact,.wording,.terminal,.owed,.competitor])|
  map({cell:(.[0]|[.fact,.wording,.terminal,.owed,.competitor]),rows:length,first:n(.attempts[0].original_exact),
   returned:n(.attempts[-1].original_exact),retries:n(.retry),first_visible:hist(.attempts[0].literal_first_wrong.index),
   first_address:hist(.attempts[0].first_address.index)}))),
 witnesses:($arms|map_values(group_by([.duplicate,.retry,.attempts[0].original_exact,.attempts[-1].original_exact])|map(.[0]|
  {id,fact,question,terminal,owed,competitor,expected,retry,assistant_offer,evidence,eligible_events,outstanding,first_home,
   attempts:[.attempts[]|{decoded_reply,terminal,discarded,original_exact,literal_first_wrong,first_address}]})))}
