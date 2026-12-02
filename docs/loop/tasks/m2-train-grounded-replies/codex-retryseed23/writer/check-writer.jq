def check($test; $message): if $test then . else error($message) end;
def without_offer: del(.baseline.passes[].home_handoff.retry_seed);
($design[0]|INDEX(.id)) as $d | .[1] as $v | .[2] as $r |
.[0] | check(length == 8 and ($v|length)==8 and ($r|length)==8; "incomplete calibration") |
to_entries | map(
  .key as $i | .value as $n | $v[$i] as $s | $r[$i] as $f | $d[$n.id] as $c |
  check($n.id == $s.id and $s.id == $f.id and $f.id == $c.id; "id") |
  check($n.baseline.empty_read_retry == $s.baseline.empty_read_retry and
        $n.baseline.empty_read_retry == $f.baseline.empty_read_retry and
        $n.baseline.empty_read_retry == $c.prior_retry; "retry decision") |
  check($n.baseline.passes[0] == $s.baseline.passes[0] and
        $n.baseline.passes[0] == $f.baseline.passes[0]; "first pass") |
  check(($f|without_offer)==$n; "wrong-address negative parity") |
  if $c.prior_retry then
    $n.baseline.passes[1] as $p | $s.baseline.passes[1] as $sp | $f.baseline.passes[1] as $fp |
    $p.home_entry.index as $k | $sp.home_handoff.retry_seed as $v | $fp.home_handoff.retry_seed as $r |
    $n.home_locator.candidate.value_end as $end |
    check($p.home_entry.action=="non_next" and $p.home_gate.opener_matched==3 and
      $v.index==$k and $r.index==$k and
      $p.steps[:$k]==$sp.steps[:$k] and $p.steps[$k].proposal_raw==$sp.steps[$k].proposal_raw;
      "entry gate or proposal") |
    check($v.status=="latched" and $v.proposed_source==$c.home_entry_start and
      $r.status=="wrong_address" and $r.proposed_source==$c.foil_entry_start and
      $r.proposed_source!=$v.proposed_source and $r.proposed_token==$v.proposed_token and
      $sp.steps[$k].action=="retry_home_seed" and $sp.steps[$k].source==$c.home_entry_start; "offer") |
    check(($sp.home_span.events|map(.actual_source))==[range($c.home_entry_start;$end+1)] and
      ($sp.home_span.events|all(.matched and .source_matches)) and
      $sp.home_span.events[0].copy_action=="entry" and
      ($sp.home_span.events[1:]|all(.copy_action=="native_next")) and
      $sp.home_span.period_source==$end and $sp.home_span.stop=="complete" and
      $sp.home_span.release_index==$sp.home_span.period_index+1; "contiguous copy and release") |
    {id:$n.id,action:$c.terminal_action,retried:true,entry_index:$k,first_pass_equal:true,
     home:$v.proposed_source,foil:$r.proposed_source,home_period:$end,
     copied:($sp.home_span.events|length),release:$sp.home_span.release_index}
  else
    check($c.prior_exact and $n==$s and $n==$f; "unreached changed") |
    {id:$n.id,action:$c.terminal_action,retried:false,unchanged:true}
  end)
| check((map(select(.retried))|length)==4; "reached count")
