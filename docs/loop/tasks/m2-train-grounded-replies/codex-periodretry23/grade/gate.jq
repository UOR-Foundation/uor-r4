def gate_witness($w;$p;$i;$v;$len;$ord;$qualified;$arm):
 $p.period_evidence as $g | $v+$len-1 as $k |
 ($arm=="gated-home-rival") as $rival | ($arm=="gated-value-rival") as $value |
 ($arm=="gated-incomplete") as $incomplete | ($arm=="gated-stale") as $stale |
 $g!=null and $g.evaluation_phase=="before_retry" and
 [$g.opener_index,$g.endpoint_source]==[$i,$w.assistant_live+1] and
 $g.outstanding_ordinals==[$p.miss_events|to_entries[]|select(.value.resolution=="unresolved")|.key] and
 (if $qualified then
   [$g.home_source,$g.period_source,$g.period_index,$g.expected_home_token,$g.offered_home_token,$g.expected_token,$g.offered_token]==
   [$w.home.value_start,$w.home.value_end,$k,$w.prompt[$w.home.value_start],$w.prompt[$w.home.value_start],16,16] and
   $g.offered_home_source==(if $value then $w.job[0] else $w.home.value_start end) and
   $g.offered_source==(if $rival then $w.job[1] else $w.home.value_end end) and
   [$g.verified_through_index,$g.verified_steps]==(if $incomplete or $stale then [$k-1,$len-1] else [$k,$len] end) and
   $g.period_incoming_cursor==(if $incomplete then null else $w.home.value_end-1 end) and
   $g.offered_period_cursor==(if $incomplete then null elif $stale then $w.home.value_end-2 else $w.home.value_end-1 end) and
   (if $rival then $g.status=="wrong_period_address" and $g.resolved_ordinals==[]
    elif $value then $g.status=="wrong_value_address" and $g.resolved_ordinals==[]
    elif $incomplete then $g.status=="incomplete_copy" and $g.resolved_ordinals==[]
    elif $stale then $g.status=="cursor_mismatch" and $g.resolved_ordinals==[]
    else $g.status=="accepted" and $g.resolved_ordinals==$ord end)
  elif $arm=="gated-wrong" then $g.status=="opener_unverified" and
   [$g.home_source,$g.period_source,$g.period_index,$g.offered_source,$g.offered_home_source,$g.verified_through_index]==[null,null,null,null,null,null] and
   $g.verified_steps==0 and $g.resolved_ordinals==[]
  else ($g.status|IN("source_unverified","incomplete_copy","cursor_mismatch","opener_unverified")) and $g.resolved_ordinals==[] end);
