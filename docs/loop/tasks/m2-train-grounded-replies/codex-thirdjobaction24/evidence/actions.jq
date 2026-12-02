def require($ok;$why): if $ok then . else error($why) end;
def count(f):map(select(f))|length;
def hist(f):map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
def winner($l): $l.held_winner // $l.ladder_winner;
def offered($d): [$d.placements[]?|{form,history,tail,empty,entry,right,wrong,status}];
def route($d;$s;$r):
  $d.next_lookup as $next | $next.ladder_winner.ladder_copy_source as $src |
  ($r.prompt|length) as $base | ($r.prompt+$s.emitted[:$next.index]) as $past | ($past|length) as $end |
  (if $src==null then null else
    [range($next.native_floor+1;$end-1) as $j | select($past[$j-1]==$past[$end-2] and $past[$j]==$past[$end-1]) | $j+1]|last end) as $match |
  require($src==null or ($src==$match and $src<$end and $past[$src]==$next.ladder_winner.token);"next Ladder copy disagrees "+$r.id) |
  {receipt:($d!=null),arm:$d.arm,offered:[$d.placements[]?|[.form,.entry[4],.right,.wrong,.status]],
   selected:[$d.selected.form,$d.selected.token,$d.selected_row_origin],
   native:((winner($d.ordinary))|[.form,.token,.source,.ladder_winner,.ladder_copy_source]),
   actual:[$s.boundary.id,$s.boundary.source],next:[$s.fourth.live.word,$s.fourth.live.source],
   next_held:$next.held_winner.token,next_ladder:[$next.ladder_winner.ladder_winner,$next.ladder_winner.token,$src],
   next_source_role:(if $src==null then null elif $src==$base+$r.first_period+2 then "live from earlier home opener"
     elif $src>=$base then "other generated token" else "other prompt token" end)};
($fixed_stop[0]|INDEX(.id)) as $ss | ($fixed_home[0]|INDEX(.id)) as $hh | ($ref[0].rows|INDEX(.id)) as $refs |
[.[]|. as $n | $ss[.id] as $stop | $hh[.id] as $home | $refs[.id] as $w | ["first","returned"][] as $k |
 $n[$k] as $ns | $stop[$k] as $s | $home[$k] as $h |
 (($ns.diagnostic!=null and $s.diagnostic!=null and $h.diagnostic!=null) and
   $ns.emitted[:$ns.at]==$s.emitted[:$s.at] and $ns.emitted[:$ns.at]==$h.emitted[:$h.at]) as $same |
 if $same then
   require((winner($s.diagnostic.ordinary))==(winner($ns.diagnostic.ordinary)) and
     (winner($h.diagnostic.ordinary))==(winner($ns.diagnostic.ordinary));"different ordinary first action proposals "+$n.id) |
   require(offered($s.diagnostic)==offered($h.diagnostic);"different available row support "+$n.id)
 else . end |
 {id:$n.id,pair:$n.pair,direction:$n.action,stage:$k,comparable:$same,
  at:$ns.at,period_source:$ns.third_period.source,with_stop:route($s.diagnostic;$s;$w),with_home:route($h.diagnostic;$h;$w)}] as $rows |
{groups:($rows|group_by([.direction,.stage])|map({direction:.[0].direction,stage:.[0].stage,n:length,
  identical_predecision:count(.comparable),ordinary:hist(.with_home.native[:4]),
  offered:hist(.with_home.offered),with_stop:hist(.with_stop.selected),with_home:hist(.with_home.selected),
  next_after_home:hist([.with_home.next,.with_home.next_held,.with_home.next_ladder[:2],.with_home.next_source_role])})),rows:$rows}
