def short:{gate,read,proposed,tuple,branch,actual,expected,wrong,exact};
map(INDEX(.id)) as [$base,$native,$eq1,$eq2,$eq3,$ge1,$ge2,$ge3] |
[$native[]|select(.cohort=="bound")|. as $r|.id as $id|
 (if $r.relation=="exactly" then [$eq1,$eq2,$eq3] else [$ge1,$ge2,$ge3] end) as $sup|
 {id,carrier,pair,target,requested,relation,status:.decision,truth:.want,
  prior:($base[$id]|short),native:(.|short),correct:($sup[$r.target-1][$id]|short)}] as $rows|
($rows|map(select(.target==1))|group_by(.pair)|map(sort_by(.relation)|reverse)) as $pairs|
{separating:(first($pairs[]|select(.[0].native.read==null and .[1].native.read!=null))//[]),
 missed:(first($pairs[]|select(.[0].native.read==.[1].native.read and .[0].correct.read!=.[1].correct.read))//[]),
 gained:(first($rows[]|select(.prior.exact==false and .native.exact==true))//null),
 later:(first($rows[]|select(.prior.wrong!=null and .native.wrong!=null and .native.wrong[0]>.prior.wrong[0]))//null)}
