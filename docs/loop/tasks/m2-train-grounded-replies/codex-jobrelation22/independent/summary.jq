def count(test): map(select(test))|length;
def scored:
  {attempts:length, exact:count(.exact), first_physical:count(.sentences[0].physical),
   second_physical:count(.sentences[1].physical),
   third_physical:count(.sentences[2].physical),
   third_text:count(.sentences[2].text),
   three_physical:count(all(.sentences[:3][];.physical)),
   saved_opening:count(.saved_opening!=null),
   relation_status:(map(select(.relation.event!=null)|.relation.event.status)|group_by(.)|map([.[0],length])),
   terminal:(map(.terminal)|group_by(.)|map([.[0],length])),
   first_error:(map(select(.wrong!=null)|{offset:.wrong[0],expected:.wrong[1],actual:.wrong[2],source:.wrong_step.source})|
     group_by([.offset,.expected,.actual])|map({offset:.[0].offset,expected:.[0].expected,actual:.[0].actual,rows:length})),
   following_second_period:(map(select(.sentences[1].physical and .after_second!=null)|.after_second|{emitted,action,form,entry})|
     group_by([.emitted,.action,.form,.entry])|map({winner:.[0],rows:length})),
   after_saved_opening:(map(select(.saved_opening!=null and .after_saved!=null)|.after_saved|{emitted,action,form,entry})|
     group_by([.emitted,.action,.form,.entry])|map({winner:.[0],rows:length}))};
["handoff-key","relation-veto","relation-source","relation-wrong"] as $arms | . as $inputs |
[
  range(0;$arms|length) as $ix | $inputs[$ix] as $rows |
  {arm:$arms[$ix],rows:($rows|length),retried:($rows|count(.retry)),
   exact_order_pairs:($rows|group_by(.pair)|count(all(.[];.phases[-1].exact))),
   by_order:($rows|group_by(.order)|map(
     {order:.[0].order,rows:length,retried:count(.retry),
      original:(map(.phases[0])|scored),returned:(map(.phases[-1])|scored)})),
   returned_cells:($rows|group_by([.order,.stratum,.wording,.ending,.mention,.fourth])|map(
     {cell:(.[0]|{order,stratum,wording,ending,mention,fourth}),rows:length,retried:count(.retry),
      exact:count(.phases[-1].exact),first_physical:count(.phases[-1].sentences[0].physical),
      second_physical:count(.phases[-1].sentences[1].physical),third_physical:count(.phases[-1].sentences[2].physical)}))}
]
