def check($ok; $why): if $ok then . else error($why) end;
($scored[0]|INDEX(.id)) as $score |
[
  .[] as $row |
  range(0;$row.baseline.passes|length) as $n |
  $row.baseline.passes[$n] as $raw | $score[$row.id] as $item |
  $item.phases[$n] as $pass | $pass.sentences[2] as $third |
  $raw.third_period as $post |
  ($post.state_lookup.index // $post.original_lookup.index // null) as $at |
  ($pass.sentences|map(.end)|index(if $at==null then -1 else $at-1 end)) as $slot |
  check($item!=null and $pass!=null and $raw.reply==$pass.reply;
    "post-third audit join: "+$row.id) |
  check($post==null or
    ($slot!=null and $raw.reply[$at-1]==16 and
     [$post.actual_token,$post.actual_source]==[$raw.steps[$at].emitted,$raw.steps[$at].source]);
    "lookup immediately follows an actual period and binds to its emission: "+$row.id) |
  {id:$row.id,order:$item.order,wording:$item.wording,ending:$item.ending,fourth:$item.fourth,phase:$n,
   returned:$pass.returned,third_physical:$third.physical,
   three_physical:all($pass.sentences[:3][];.physical),
   lookup:($post!=null),index:$at,terminal:$raw.terminal,
   looked_after:(if $slot==null then null else $slot+1 end),
   looked_after_physical:(if $slot==null then null else $pass.sentences[$slot].physical end),
   prior_period:(if $at==null then null else $raw.steps[$at-1]|{index,action,emitted,source,form,entry} end),
   following_period:(if $at==null then null else $raw.steps[$at]|{index,action,emitted,source,form,entry} end),
   lookup_winner:($post.state_lookup.winner|{form,token,source,entry})}
] as $attempts |
{phase_groups:($attempts|group_by([.order,.phase,.returned,.third_physical,.three_physical,.lookup,.looked_after,.looked_after_physical])|
  map({order:.[0].order,phase:.[0].phase,returned:.[0].returned,third_physical:.[0].third_physical,
       three_physical:.[0].three_physical,lookup:.[0].lookup,looked_after:.[0].looked_after,
       looked_after_physical:.[0].looked_after_physical,attempts:length})),
 details:[$attempts[]|select(.lookup or .three_physical)]}
