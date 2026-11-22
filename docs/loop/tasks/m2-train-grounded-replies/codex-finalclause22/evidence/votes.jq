map({id, passes:[.baseline.passes[] |
 .instruction_carry as $c|.third_period as $t |
 {written:$c.written_state,used:$c.consume.state,consumed_at:$c.consume.index,
  reason:$c.feature.reason,start:$c.feature.scan_start,end:$c.feature.scan_end,
  stop:$c.feature.stop_score,home:$c.feature.home_score,stop_keys:$c.feature.stop_matches,home_keys:$c.feature.home_matches,
  placements:$t.placements,rows:[$t.state_lookup.rows[]?|select(.tier=="own" and .stage=="answer" and any(.entries[]?;.status=="qualified"))|.form],
  winner:$t.state_lookup.winner.form,token:$t.actual_token}]})
