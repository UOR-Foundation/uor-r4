def readstep:
 if .==null then null else {index,emitted,source,action,kind,form,lookup_cursor} end;
($raw[0]|INDEX(.id)) as $rows |
map(. as $g | $rows[.id].baseline as $w |
 .passes |= [range(0;length) as $k | .[$k] as $grade | $w.passes[$k] as $p |
  ($grade.second.offset + ($grade.second.expected_ids|length) - 1) as $period |
  $p.home_span as $span | $p.home_release_lookup as $release |
  $grade + {handoff:$p.home_handoff,
  period:{offset:$period,source_expected:($grade.second.expected_address+($grade.second.expected_ids|length)-1),
   emitted:($p.steps[$period]|readstep),following:($p.steps[$period+1]|readstep),
   cursor_stop:$span.stop,period_index:$span.period_index,period_source:$span.period_source,
   release_index:$span.release_index,release_cursor:$release.incoming_cursor,
   lookup_outcome:$release.outcome,lookup_winner:$release.winner.token,
   verified_release:($grade.second.through_period_physical and $span.stop=="complete" and
   $span.period_index==$period and $span.period_source==($grade.second.expected_address+($grade.second.expected_ids|length)-1) and
   $span.release_index==$period+1 and $release.index==$period+1 and $release.incoming_cursor==$span.period_source)}}])
