($grades[0].rows|INDEX(.id)) as $g |
[.[] as $row|$g[$row.id] as $r|$row.baseline.passes[0] as $p|$p.job_carry as $c|select($c!=null)|
 $c.restore_lookup as $l|$p.steps[$l.index] as $step|
 if $l==null or $step==null or $p.steps[$l.index-1].emitted!=16 then error("missing post-third native lookup") else . end |
 {id:$row.id,pair:$r.pair_id,intent:$r.intent,job:$r.job,home:$r.home,anchor:$c.anchor_index,
  restore:$l.index,expected_at_restore:$r.gold[$l.index],winner:$l.winner,outcome:$l.outcome,actual:$step.emitted,source:$step.source,
  fallback:$step.fallback,terminal:$p.terminal,exact:$r.arms.verified.exact}] as $rows |
 {by_intent:($rows|group_by(.intent)|map({intent:.[0].intent,n:length,
  at_restore:(group_by([.outcome,.winner,.actual,.source,.fallback])|map({pattern:([.[0].outcome,.[0].winner,.[0].actual,.[0].source,.[0].fallback]),n:length}))})),
  exact_repeat_pairs:($rows|group_by(.pair)|map(INDEX(.intent))|map(select(.near.exact and .away.exact)|.away.pair)),rows:$rows}
