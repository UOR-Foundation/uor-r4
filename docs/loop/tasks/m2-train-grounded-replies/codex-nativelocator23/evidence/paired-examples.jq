def view:{span,read,locator_status,gate,actual,wrong,exact,admitted};
map(INDEX(.id)) as [$p,$s,$c,$o] | ($conditions[0]|INDEX(.id)) as $ann |
[ $s[] | .id as $id | .pair as $pair | . as $a |
 {id,pair,condition,location,first:$ann[$id].first_clause,second:$ann[$id].second_clause,
  command_span:.command,other_span:.other,positional:($p[$id]|view),content:(.|view),
  command:($c[$id]|view),other:($o[$id]|view)} ] | group_by(.pair) |
map(select(length==2) | sort_by(.location)) as $pairs |
{later:(first($pairs[] | select(.[0].condition=="determinate" and .[0].positional.wrong!=null and
 .[0].content.wrong!=null and .[0].positional.wrong[0]<.[0].content.wrong[0]))//[]),
 newly_exact:(first($pairs[] | select(.[0].condition=="determinate" and .[0].positional.exact==false and .[0].content.exact==true))//[]),
 conflict:(first($pairs[]|select(.[0].condition=="conflict"))//[])}
