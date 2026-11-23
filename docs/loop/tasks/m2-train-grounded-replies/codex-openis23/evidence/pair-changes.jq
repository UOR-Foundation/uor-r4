def n(f): map(select(f))|length;
def totals:
 {rows:length,first_recovered:n(.native.first==false and .verified.first),
  first_regressed:n(.native.first and .verified.first==false),returned_recovered:n(.native.last==false and .verified.last),
  returned_regressed:n(.native.last and .verified.last==false),retries_avoided:n(.native.retry and .verified.retry==false),
  retries_added:n(.native.retry==false and .verified.retry),verified_exact_discarded:n(.verified.first and .verified.retry),
  same_rival_grade:n(.native==.rival),both_first_and_returned_verified:n(.verified.first and .verified.last)};
def endpoint: {first:.passes[0].physical,last:.passes[-1].physical,retry};
($v|INDEX(.id)) as $vi|($w|INDEX(.id)) as $wi|($conditions[0]|INDEX(.id)) as $c|
map(. as $n|{id,fact:$c[.id].fact_id,question:$c[.id].question_id,terminal:$c[.id].terminal_action,foil:$c[.id].competitor,
 native:($n|endpoint),verified:($vi[.id]|endpoint),rival:($wi[.id]|endpoint)})|
{overall:totals,by_fact_question:(group_by([.fact,.question])|map({fact:.[0].fact,question:.[0].question,result:totals}))}
