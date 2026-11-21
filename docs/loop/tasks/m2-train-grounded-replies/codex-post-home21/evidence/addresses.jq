# Project pre-intervention baseline reads. Lists retain order and repeated queries.
def readkey: [.tier,.form,.form_index,.history,.tail,.empty,.stage];
($manifest[0]|INDEX(.id)) as $m |
[.[] as $p | $m[$p.id] as $c | select($c.intent=="continue" or $c.intent=="extend") |
 $p.baseline.passes[-1] as $pass | $pass.home_release_lookup as $l |
 {id:$p.id,pair_id:$c.pair_id,wording:$c.wording,intent:$c.intent,reached_home:($l!=null),
  prompt:$p.prompt,reply:$pass.reply,raw_forms:($p.baseline.form_route.unpromoted_forms//null),
  promoted_forms:($p.baseline.form_route.promoted_forms//$pass.form_lookup.original_forms//$l.original_forms),
  job_period_lookup:($pass.form_lookup|if .==null then null else {history,forms,ahead,index,state} end),
  home_source:$pass.home_span.start,home_period:$pass.home_span.period_source,
  release_index:$l.index,lookup:(if $l==null then null else
   {history:$l.history,forms:$l.forms,ahead:$l.ahead,keys:[$l.rows[]|readkey],mask:$l.state,
    empty_read:$l.empty_read,missed_before:$l.missed_before,incoming_cursor:$l.incoming_cursor,
    winner:$l.winner,outcome:$l.outcome} end),
  steps:[ $pass.steps[]|select($l==null or .index<=$l.index)|
    {i:.index,token:.emitted,src:.source,history:.raw[6:14],form,kind,entry}] }]
