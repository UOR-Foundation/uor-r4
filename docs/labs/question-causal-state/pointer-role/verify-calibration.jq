def require($ok; $why): if $ok then . else error($why) end;
def pass($reply; $j): $reply.baseline.passes[$j];
[
  range($native[0] | length) as $i |
  $native[0][$i] as $n | $block[0][$i] as $b | $assistant[0][$i] as $a |
  {id:$n.id}
  | require($n.id == $b.id and $n.id == $a.id and $n.prompt == $b.prompt and $n.prompt == $a.prompt; "row identity")
  | [
    range($n.baseline.passes|length) as $j |
    pass($n;$j) as $np | pass($b;$j) as $bp | pass($a;$j) as $ap |
    $np.form_order.event as $ne | $bp.form_order.event as $be | $ap.form_order.event as $ae |
    if $ne == null then
      require($be == null and $ae == null and
        ($np|del(.form_order)) == ($bp|del(.form_order)) and
        ($np|del(.form_order)) == ($ap|del(.form_order)); "off-boundary pass diverged") |
      {eligible:false}
    else
      $ne.decision.index as $k |
      ($n.prompt|length) as $start |
      $ne.user_span as $user |
      $ne.winner.source as $source |
      ($source != null and $source >= $user[0] and $source < $user[1]) as $in_question |
      require($be.decision.index == $k and $ae.decision.index == $k and
        $np.steps[:$k] == $bp.steps[:$k] and
        $np.steps[:$k] == $ap.steps[:$k]; "pre-boundary divergence") |
      require(([$ne.rows[], $be.rows[], $ae.rows[]] | length) > 0 and
        $ae.assistant_sentence[0] == $start and $ae.assistant_address == $start + 1 and
        $ae.assistant_native_addressable == false; "assistant source bounds") |
      if $in_question then
        require($be.touched and $ae.touched and
          ($be.emitted_source == null or
             ($be.emitted_source < $user[0] or $be.emitted_source >= $user[1])) and
          $ae.rows[$ae.winner.row].bound_slot == $ae.winner.slot and
          $ae.winner.entry == $ne.winner.entry and
          $ae.winner.source == $ae.assistant_address and
          $ae.emitted_source == $ae.assistant_address and
          $ae.emitted_token == $ap.reply[1] and
          $ap.steps[$k].source == $ae.assistant_address; "eligible role readback") |
        {eligible:true,intervened:true,relative_family:$ae.assistant_in_trained_family,
          native:$ne.emitted_token,block:$be.emitted_token,assistant:$ae.emitted_token,
          block_source:$be.emitted_source,assistant_source:$ae.emitted_source}
      else
        require($np.steps == $bp.steps and $np.steps == $ap.steps; "untouched lookup diverged") |
        {eligible:true,intervened:false}
      end
    end
  ][]
] as $checks |
{
  passes:($checks|length),
  off_boundary:($checks|map(select(.eligible == false))|length),
  intervened:($checks|map(select(.intervened == true))|length),
  relative_family:($checks|map(select(.intervened == true and .relative_family == true))|length),
  relative_extension:($checks|map(select(.intervened == true and .relative_family == false))|length)
}
