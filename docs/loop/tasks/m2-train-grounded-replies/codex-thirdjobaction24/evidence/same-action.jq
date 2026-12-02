# Compare the remaining raw suffix when the ordinary lookup and the supplied state emitted the same token.
($native[0].rows|INDEX(.id)) as $ns | ($stop[0].rows|INDEX(.id)) as $ss | ($home[0].rows|INDEX(.id)) as $hh |
[.rows[]|select(.reached)|. as $w|($w.third_period+1) as $b |
 [["stop",$ss[.id]],["home",$hh[.id]]][] as [$state,$other] |
 [["first",0],["returned",-1]][] as [$stage,$k] | $ns[.id].passes[$k] as $n | $other.passes[$k] as $o |
 select($n.steps[$b]!=null and $o.steps[$b]!=null and $n.steps[:$b]==$o.steps[:$b] and
   $n.steps[$b].emitted==$o.steps[$b].emitted and $n.steps[$b].source==$o.steps[$b].source) |
 {id:$w.id,pair:$w.pair,direction:$w.release_action,stage:$stage,state:$state,at:$b,boundary:$o.steps[$b].emitted,
  identical_remaining_raw:($n.steps[($b+1):]==$o.steps[($b+1):]),identical_text:($n.reply==$o.reply),
  identical_terminal:($n.terminal==$o.terminal)}] as $rows |
{groups:($rows|group_by([.direction,.stage,.state])|map({direction:.[0].direction,stage:.[0].stage,state:.[0].state,n:length,
  same_raw:map(select(.identical_remaining_raw))|length,same_text:map(select(.identical_text))|length,
  same_terminal:map(select(.identical_terminal))|length})),rows:$rows}
