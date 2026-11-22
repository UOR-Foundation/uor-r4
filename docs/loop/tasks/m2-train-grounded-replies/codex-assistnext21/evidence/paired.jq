def readout($p):
 {reply:$p.reply,index_you:$p.opener_index,opener_source:$p.opener.source,live:$p.live,in_token:$p.in_token,
  live_in:$p.emits_live_in,live_in_from_assistant:$p.addressed_live_in,home:$p.second,
  fourth_home:$p.fourth,first_wrong:$p.first_wrong,terminal:$p.terminal,exhaustion:$p.exhaustion,
  exact:$p.exact,trace:$p.intervention};
($native[0]|INDEX(.id)) as $baseline |
map(. as $row | $baseline[.id] as $b |
 if $b.gold!=$row.gold or $b.cohort!=$row.cohort then error("paired identity mismatch") else . end |
 {id,pair,intent,wording,cohort,expected:$row.gold,assistant_address:$row.passes[-1].assistant_start,
  baseline_first:readout($b.passes[0]),baseline_returned:readout($b.passes[-1]),
  next_first:readout($row.passes[0]),next_returned:readout($row.passes[-1])})
