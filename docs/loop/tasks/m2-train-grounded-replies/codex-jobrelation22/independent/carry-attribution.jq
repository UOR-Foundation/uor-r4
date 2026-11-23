def check($ok; $why): if $ok then . else error($why) end;
[
  .[] as $row | $row.baseline.passes | to_entries[] |
  .key as $phase | .value as $p |
  select($p.role_handoff.key_recovery.status=="consumed" and $p.role_handoff.job_period!=null) |
  $p.role_handoff.release as $release | $p.role_handoff.job_period as $period | $p.job_carry as $carry |
  $p.third_period as $post |
  check($carry.anchor_index==$release.index and $carry.anchor_token==2997 and
    [$carry.end.index,$carry.end.reason]==[$period.index,"period"] and
    [$carry.restore_lookup.index,$post.original_lookup.index,$post.state_lookup.index]==
      [range(0;3)|$period.index+1] and
    $p.steps[$period.index].source==$period.source and $period.token==16 and
    [$post.actual_token,$post.actual_source]==[$p.steps[$period.index+1].emitted,$p.steps[$period.index+1].source];
    "stored-key anchor, physical period stop or restore mismatch: "+$row.id) |
  {id:$row.id,phase:$phase,anchor_index:$carry.anchor_index,period_index:$period.index,
   period_address:$period.source,restore_index:$carry.restore_lookup.index,restored_token:$post.actual_token}
] as $attempts |
{by_phase:($attempts|group_by(.phase)|map({phase:.[0].phase,attempts:length,
  restored:(group_by(.restored_token)|map([.[0].restored_token,length]))})),attempts:$attempts}
