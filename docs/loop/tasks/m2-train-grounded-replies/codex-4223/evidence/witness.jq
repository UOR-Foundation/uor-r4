def word: . as $v|if .==null then null elif .==1 then "<EOS>" else $pieces[0][$v]|implode end;
def seen: if .==null then null else {offset:.[0],expected:(.[1]|word),emitted:(.[2]|word),expected_source:.[3],emitted_source:.[4]} end;
def phase:
 if .==null then null else {exact_text:.exact,exact_source:.physical,first_wrong:(.wrong|seen),
  first_source_or_word:(.physical_wrong|seen),termination:.terminal,final_home_opening:.gate,
  home_value_source:.entry_step.source,home_period_source:.period_step.source,after_home:(.after_period.emitted|word)} end;
def arm:
 {status:.locator.status,span:.locator.candidate,admitted:.locator.admitted_start,attempts:(.passes|length),first:(.passes[0]|phase),returned:(.passes[-1]|phase)};
(.|map(INDEX(.id))) as [$sup,$lit,$rel]|($conditions[0]|INDEX(.id)) as $c|($refs[0]|INDEX(.id)) as $g|
[$sup[] as $s| $s.id as $id | $c[$id] as $t |
 {id:$id,assertion:$t.assertion,competitor:$t.competitor,order:$t.mention_order,condition:$t,terminal:$s.stop,
 source:[$s.home,$s.home_end],job:$s.job,words:($g[$id].home[3:-1]|map(word)|join("")),user_turn:$g[$id].second_user,
 supplied:($s|arm),literal:($lit[$id]|arm),relation:($rel[$id]|arm)}] |
group_by(.assertion)|map({assertion:.[0].assertion,
 accepted_exact:(first(.[]|select(.relation.returned.exact_source==true and .terminal=="home"))//null),
 accepted_wrong:(first(.[]|select(.relation.attempts>0 and .relation.returned.exact_source==false))//null),
 shared_wrong:(first(.[]|select(.supplied.returned.exact_source==false and .relation.attempts>0))//null),
 absent:(first(.[]|select(.relation.attempts==0 and .terminal=="home"))//null)})
