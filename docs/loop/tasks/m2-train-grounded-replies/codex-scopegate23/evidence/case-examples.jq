def cut:{gate,proposed,read,branch,actual,expected,wrong,exact};
map(INDEX(.id)) as [$b,$n,$a,$w]|[$n[]|. as $r|.id as $id|
 {id,pair:.pred_pair,placement:.placement_pair,condition,applies,want,requested,body,qualifier,scope,wording,location,
 baseline:($b[$id]|cut),native:(.|cut),allow:($a[$id]|cut),block:($w[$id]|cut)}] as $rows|
($rows|map(select(.pair!=null))|group_by(.pair)|map(sort_by(.applies))) as $pairs |
{repeat_pair:(first($pairs[]|select(length==2 and .[0].requested=="repeat" and .[0].native.read==true and .[1].native.read==null))//[]),
 omit_pair:(first($pairs[]|select(length==2 and .[0].requested=="no-repeat" and .[0].native.read==false and .[1].native.read==null))//[]),
 native_unresolved:(first($pairs[]|select(length==2 and .[0].native.read!=.[0].allow.read))//[]),
 later:(first($rows[]|select(.baseline.wrong!=null and .native.wrong!=null and .baseline.wrong[0]<.native.wrong[0]))//null),
 restored:(first($rows[]|select(.baseline.exact==false and .native.exact==true))//null),
 unmet_with_output_error:(first($rows[]|select(.applies=="WITHHOLD" and .native.read==null and .native.exact==false))//null),
 count:(first($rows[]|select(.scope=="whole_reply_count" and .baseline.read!=.native.read and .native.read==.want))//null)}
