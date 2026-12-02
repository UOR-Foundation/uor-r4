def scrub($i):
  del(.form_order, .job_carry.decisions[$i].lookup.rows);
(INDEX($rev[0][];.id)) as $r |
[.[] as $row | $r[$row.id] as $b |
  if $row.baseline.empty_read_retry!=$b.baseline.empty_read_retry or
    ($row.baseline.passes|length)!=($b.baseline.passes|length)
  then error("different retry/discard trajectory")
  else range(0;($row.baseline.passes|length)) as $p |
    $row.baseline.passes[$p] as $np | $b.baseline.passes[$p] as $rp |
    if ($np|scrub(0))!=($rp|scrub(0)) then error("non-choice state changed: "+$row.id)
    else {target:$np.form_order.event.decision.index,
       first_unresolved:([$np.miss_events[]|select(.resolution=="unresolved")|
         [.index,.form,.entry,.dependency.failure]][0]),
       terminal:$np.terminal,
       tokens_after_choice:(($np.reply|length)-$np.form_order.event.decision.index-1)}
    end
  end] as $scopes |
{passes:($scopes|length),targets:([$scopes[]|select(.target!=null)]|length),
 terminal_offsets:([$scopes[]|[.terminal,.tokens_after_choice]]|group_by(.)|map({trace:.[0],n:length})),
 first_unresolved:([$scopes[].first_unresolved]|group_by(.)|map({trace:.[0],n:length}))}
