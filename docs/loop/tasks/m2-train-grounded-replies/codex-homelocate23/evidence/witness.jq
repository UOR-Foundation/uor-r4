def word($v):if $v==null then null elif $v==1 then "<EOS>" else $pieces[0][$v]|implode end;
def decoded:map(word(.))|join("");
def diff: if .==null then null else {index:.[0],expected:word(.[1]),emitted:word(.[2]),expected_source:.[3],source:.[4]} end;
def attempt:
 {exact:.physical,visible:(.wrong|diff),physical:(.physical_wrong|diff),termination:.terminal,
  late_opener:.gate,value_source:.entry_step.source,period_source:.period_step.source,released_token:.after_period.emitted};
($conds[0]|INDEX(.id)) as $cs|($refs[0]|INDEX(.id)) as $refs |
map(INDEX(.id)) as [$sup,$find,$rival,$late] |
[$find[] | . as $f|$refs[.id] as $g |$cs[.id] as $c|
 {id,pair:$c.home_placement_pair,placement:$c.home_placement,stop,owed,order,job,home,home_end,
 home_value:($g.home[3:-1]|decoded),job_value:($g.job[3:-1]|decoded),first_word:word(.first_value_token),
 candidate:.locator.candidate,discovered_start:.locator.admitted_start,job_proposal:$rival[.id].locator.proposed_start,
 foil_status:$rival[.id].locator.status,foil_attempts:($rival[.id].passes|length),
 supplied:($sup[.id].passes[-1]|attempt),discovered:(.passes[-1]|attempt),late:($late[.id].passes[-1]|attempt),
 first:(.passes[0]|attempt),retried:.retry}] as $rows |
($rows|map(select(.pair!=null))|group_by(.pair)|map(sort_by(.placement!="standard"))) as $pairs |
{moved_failure:(first($pairs[]|select(.[0].discovered.exact and (.[1].discovered.exact|not)))//null),
 moved_pass:(first($pairs[]|select(.[0].discovered.exact and .[1].discovered.exact))//null),
 late_active:(first($rows[]|select(.discovered.exact and (.late.exact|not)))//null),
 unchanged_failure:(first($rows[]|select((.supplied.exact|not) and (.discovered.exact|not)))//null)}
