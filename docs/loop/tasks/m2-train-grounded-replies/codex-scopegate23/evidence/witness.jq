def view:{id,gate,proposed,read,actual,wrong,exact};
map(INDEX(.id)) as [$n,$a,$b] |
[$n[]|select(.pred_pair!=null)|. as $r|{id,pair:.pred_pair,applies,requested,scope,qualifier,body,
   native:(.|view),correct:(if .applies=="APPLIES" then $a[.id] else $b[.id] end|view)}]|
group_by(.pair)|map(sort_by(.applies)) as $twins |
{omit:first($twins[]|select(.[0].requested=="no-repeat" and .[0].native.exact==false and .[0].native.wrong[0]==23
    and .[0].correct.exact and .[1].correct.read==null and .[1].correct.wrong[0]==23)),
 repeat:first($twins[]|select(.[0].requested=="repeat" and .[0].native.wrong[0]==23
    and .[0].correct.wrong[0]>23 and .[1].correct.read==null))}
