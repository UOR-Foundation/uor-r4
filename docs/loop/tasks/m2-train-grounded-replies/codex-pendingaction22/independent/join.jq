def require($ok; $why): if $ok then . else error($why) end;
def metadata:
  {id,order,owed,terminal_action,order_pair,repeat_pair,terminal_pair,wording,repeat_wording,ending,ordinary_exact};
def attempt_shape:
  {phase,returned,reply,terminal,first_two_steps,second_release,third_release};

.[0] as $baseline | (.[1]|INDEX(.id)) as $none | (.[2]|INDEX(.id)) as $job |
(.[3]|INDEX(.id)) as $inferred |
require(all([$none,$job,$inferred][]; length==($baseline|length)); "arm row counts") |
[$baseline[] as $row | $none[$row.id] as $n | $job[$row.id] as $j | $inferred[$row.id] as $i |
  require(all([$n,$j,$i][]; metadata==($row|metadata)); "matched case metadata: "+$row.id) |
  ([($n.phases|length),($j.phases|length),($i.phases|length),($row.phases|length)]|min) as $shared |
  require(all(range(0;$shared); . as $at |
    $n.phases[$at] as $a | $j.phases[$at] as $b | $i.phases[$at] as $c |
    ($row.phases[$at]) as $frozen |
    (($a.pending.opportunity!=null or $b.pending.opportunity!=null) |
      if . then $a.first_two_steps==$b.first_two_steps and
        $a.first_two_steps==$frozen.first_two_steps and
        $a.pending.opportunity.index==$b.pending.opportunity.index else true end)
    and ($c|attempt_shape)==(if $c.pending.bit==null then $frozen|attempt_shape
      elif $c.pending.bit then $b|attempt_shape else $a|attempt_shape end));
    "constant arms share the verified antecedent and inferred follows its own evidence: "+$row.id) |
  ($row|metadata) +
  {arms:{baseline:$row,none:$n,job:$j,
    correct:(if $row.owed then $j else $n end),
    swapped:(if $row.owed then $n else $j end),
    inferred:$i},
   contrasts:{initial_reply:($n.phases[0].reply!=$j.phases[0].reply),
     returned_reply:($n.phases[-1].reply!=$j.phases[-1].reply),
     actual_retry_pattern:($n.retry!=$j.retry),
     initial_shared_prefix:($n.phases[0].first_two_steps==$j.phases[0].first_two_steps),
     returned_shared_prefix:($n.phases[-1].first_two_steps==$j.phases[-1].first_two_steps),
     inferred_as_none:(($i.phases|map(attempt_shape))==($n.phases|map(attempt_shape))),
     inferred_as_job:(($i.phases|map(attempt_shape))==($j.phases|map(attempt_shape)))}}]
