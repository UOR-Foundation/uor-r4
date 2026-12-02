def stream:
 {reply,terminal,exact,first_wrong,handoff,period,
  addressed_second:.second.through_period_physical,surface_second:.second.through_period_surface,
  addressed_fourth:.fourth.through_period_physical,opener:.opener.source,next:.live.source};
def arms: {retry,first:(.passes[0]|stream),returned:(.passes[-1]|stream)};
($handoff[0]|INDEX(.id)) as $good | ($wrong[0]|INDEX(.id)) as $bad |
map(. as $b | $good[.id] as $t | $bad[.id] as $w |
 if $b.gold!=$t.gold or $b.gold!=$w.gold then error("unaligned arms") else
 {id,pair,wording,intent,cohort,expected:.gold,baseline:($b|arms),handoff:($t|arms),wrong:($w|arms)} end)
