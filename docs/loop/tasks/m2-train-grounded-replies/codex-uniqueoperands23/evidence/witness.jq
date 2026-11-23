def brief:{read,applied,gate,actual,expected,wrong,exact,terminal};
($coord[0]|INDEX(.id)) as $source|
map(INDEX(.id)) as [$baseline,$unique,$correct,$wrong]|
[$unique[]|.id as $id|{id,cohort,relation,target,carrier,sign,source:($source[$id]|{scope,status,counts,selected,right,wrong,raw}),
  clause, baseline:($baseline[$id]|brief),unique:(.|brief),correct:($correct[$id]|brief),wrong_slot:($wrong[$id]|brief)}] as $all|
{formerly_wrong:(first($all[]|select(.cohort=="bound" and .relation=="at_least" and .baseline.exact==false and .unique.exact))//null),
 later:(first($all[]|select(.cohort=="bound" and .unique.wrong!=null and .baseline.wrong!=null and .unique.wrong[0]>.baseline.wrong[0]))//null),
 nested:(first($all[]|select(.cohort=="overlapping_referent" and .source.status=="multiple_candidates"))//null),
 changed_truth:(first($all[]|select(.cohort=="competing_mixed_relation" and .target==1))//null),
 baseline_acted_on_rival:(first($all[]|select(.cohort!="bound" and .baseline.read!=null and .source.status=="multiple_candidates" and .unique.read==null))//null)}
