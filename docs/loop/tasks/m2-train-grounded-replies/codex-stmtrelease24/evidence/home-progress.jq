def n(f):map(select(f))|length;
def hist(f):map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
($ref[0].rows|INDEX(.id)) as $w|($raw[0].rows|INDEX(.id)) as $x|
[.[]|select(.reached)|.id as $id|$w[$id] as $r|$x[$id].passes[-1] as $p|($r.first_period+1) as $at|
 ($r.sources.home.period-$r.sources.home.start+1) as $n|($at+3) as $home|
 {id,pending,order:.conditions.order,family:.conditions.family,exact:.ret.exact,
  job:(.ret.boundary.opening and .ret.boundary.copied),
  next_id:$p.reply[$at],live:$p.reply[$at+1],in:$p.reply[$at+2],home_source:$r.sources.home.start,home_period:$r.sources.home.period,
  home_opens:($p.reply[$at:$home]==[617,2097,315]),
  entry:($p.steps[$home].source==$r.sources.home.start),
  full_home:($p.reply[$at:$home]==[617,2097,315] and (all(range(0;$n);. as $i|
    $p.steps[$home+$i].source==$r.sources.home.start+$i))),
  home_next:($p.reply[$home+$n]),terminal:$p.terminal,receipt:($p.release_receipts[0]//{}),
  diff:.ret.wrong,physical:.ret.physical}] as $a|
def counts:{n:length,first_clause:n(.job),right_first:n((.pending=="stop" and .next_id==1) or (.pending=="home" and .next_id==617)),
 full_home_opener:n(.job and .home_opens),entry:n(.job and .home_opens and .entry),original_home_period:n(.job and .full_home),
 both_then_eos:n(.job and .full_home and .home_next==1),exact:n(.exact),next:hist(.next_id),receipts:hist([.receipt.status,.receipt.lookup]),
 after_first:hist({next:.next_id,successor:.live}),terminal:hist(.terminal)};
{by_action:($a|group_by(.pending)|map({action:.[0].pending,counts:counts})),
 by_role_order:($a|group_by([.pending,.order])|map({action:.[0].pending,order:.[0].order,counts:counts})),
 examples:($a|group_by([.pending,.receipt.status,.next_id,.live,.full_home,.exact])|map(.[0]))}
