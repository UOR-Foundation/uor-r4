def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],count:length});
def statepairs:map([.whole.written,.clause.written])|hist;
def probs:
 {n:length,written:statepairs,changed:n(.whole.written!=.clause.written),changed_row:n(.whole.winner!=.clause.winner),
  new_positive_stop:n(.whole.written!="stop" and .clause.written=="stop"),lost_positive_stop:n(.whole.written=="stop" and .clause.written!="stop"),
  home_to_abstain:n(.whole.written=="home" and .clause.written=="abstain"),lost_home_keys:(map(.whole.home-.clause.home)|add),
  lost_stop_keys:(map(.whole.stop-.clause.stop)|add),
  unchanged_stop_keys:n(.clause.stop==.whole.stop),unchanged_home_keys:n(.clause.home==.whole.home),
  recovered:n((.whole_exact|not) and .clause_exact),regressed:n(.whole_exact and (.clause_exact|not))};
map({id,pair,wording,intent,ending,negated_home_pair:.annotation.negated_home_pair,
 whole:.whole[-1].vote,clause:.clause[-1].vote,whole_exact:.whole[-1].exact,clause_exact:.clause[-1].exact}|
 if (.clause.stop_keys-.whole.stop_keys|length)>0 or (.clause.home_keys-.whole.home_keys|length)>0 then error("clause introduced a new vote key: "+.id) else . end )|
{all:probs,by_intent:(group_by(.intent)|map({intent:first.intent}+probs)),
 by_subgroup_intent:(group_by([.negated_home_pair,.intent])|map({negated_home_pair:first.negated_home_pair,intent:first.intent}+probs)),
 pair_transitions:([group_by(.pair)[]|sort_by(.intent)|[.[1],.[0]]|
  {whole:map(.whole.winner),clause:map(.clause.winner)}]|hist),
 family_votes:(group_by([.wording,.intent])|map({wording:first.wording,intent:first.intent,
  votes:(map([.whole.stop,.whole.home,.clause.stop,.clause.home])|hist)}))}
