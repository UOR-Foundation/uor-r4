# Verify any native Ladder copy address using the actual causal prefix and two scalar token comparisons.
def hist(f): map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
($ref[0].rows|INDEX(.id)) as $labels |
[.[]|. as $r | $labels[.id] as $w |
 ["first","returned"][] as $k | $r[$k] as $p | select($p.auth_release and $p.original_lookup!=null) |
 ($w.prompt|length) as $base | ($w.prompt+$p.emitted[:$p.at]) as $past | ($past|length) as $end |
 $p.original_lookup as $lookup | $lookup.floor as $floor | $lookup.ladder as $ladder | $ladder.ladder_copy_source as $src |
 (if $floor==null then error("missing Ladder floor "+$r.id) elif $end-$floor<3 then null else
   [range($floor+1;$end-1) as $i |
    select($past[$i-1]==$past[$end-2] and $past[$i]==$past[$end-1]) | $i+1] | last end) as $match |
 if $src!=null and ($src!=$match or $src>=$end or $past[$src]!=$ladder.token) then error("Ladder address reconstruction failed "+$r.id)
 else {id:$r.id,pair:$r.pair,action:$r.action,stage:$k,at:$p.at,token:$p.boundary.word,
   issued_token:$p.boundary.id,issued_source:$p.boundary.source,prior_held:$lookup.held.token,
   ladder_token:$ladder.token,ladder_route:$ladder.ladder_winner,copy_source:$src,
   earlier_pair:(if $src!=null then [$src-2,$src-1] else null end),
   source_role:(if $src==null then null elif $src==$base+$w.first_period+1 then "first home opener"
     elif $src==$base+$w.home_period+1 then "repeated job opener" elif $src>=$base then "other generated token"
     elif any($w.user_ranges[]?;.[0]<=$src and $src<.[1]) then "earlier user token" else "other prompt token" end)} end] as $rows |
{stages:($rows|group_by([.action,.stage])|map({action:.[0].action,stage:.[0].stage,n:length,
   result:hist([.ladder_route,.source_role,.token,.issued_source,.prior_held])})),rows:$rows}
