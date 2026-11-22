($manifest[0]|INDEX(.id)) as $m |
[.[] as $row|$m[$row.id] as $c |
 $row.baseline.passes[-1] as $p|$p.job_carry.restore_lookup as $l|
 {id:$row.id,pair:$c.pair_id,wording:$c.wording,intent:$c.intent,k:$l.index,
  prefix:(if $l==null then null else $p.reply[:$l.index] end),
  query:(if $l==null then null else {forms:$l.forms,history:$l.history,ahead:$l.ahead,empty:$l.empty_read,
   keys:[$l.rows[]|[.form,.form_index,.history,.tail,.tier,.stage,.empty]],outcome:$l.outcome} end),
  next:(if $l==null then null else $p.steps[$l.index].emitted end)}]|
 group_by(.pair)|map(INDEX(.intent))|map(. as $p|
 {pair:$p.stop.pair,wording:$p.stop.wording,reached:[$p.stop.k,$p.continue.k],tokens:[$p.stop.next,$p.continue.next],
  prefix_same:($p.stop.prefix==$p.continue.prefix),query_same:($p.stop.query==$p.continue.query),
  forms_same:($p.stop.query.forms==$p.continue.query.forms),history_same:($p.stop.query.history==$p.continue.query.history),
  ahead:[$p.stop.query.ahead,$p.continue.query.ahead]}) as $rows |
 {reached_pairs:([$rows[]|select(all(.reached[];.!=null))]|{n:length,
   prefix_same:(map(select(.prefix_same))|length),query_same:(map(select(.query_same))|length),
   next:(group_by(.tokens)|map([.[0].tokens,length]))}),rows:$rows}
