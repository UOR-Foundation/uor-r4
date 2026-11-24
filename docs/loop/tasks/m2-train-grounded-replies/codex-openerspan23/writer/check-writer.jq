def ensure($test;$message): if $test then . else error($message) end;
def strip_offer: del(.baseline.passes[].assistant_span);
def exact($row;$gold): {first:($row.baseline.passes[0].reply==$gold),returned:($row.baseline.reply==$gold),retry:$row.baseline.empty_read_retry};
($refs[0]|INDEX(.id)) as $ref | ($gold[0]|INDEX(.id)) as $gs | . as $all |
ensure(all(.[];length==8);"finite size") |
[range(0;8) as $i | [$all[] | .[$i]] as [$n,$s,$w,$t] |
  $n.id as $id | $ref[$id] as $r | $gs[$id].gold as $g |
  $n.baseline.passes[0] as $np | $s.baseline.passes[0] as $sp |
  $sp.assistant_span as $e | $w.baseline.passes[0].assistant_span as $wrong | $t.baseline.passes[0].assistant_span as $stale |
  ensure(all([$s,$w,$t][];.id==$id and .baseline.passes[1:]==$n.baseline.passes[1:] and all(.baseline.passes[1:][];has("assistant_span")|not));"id or retry arm") |
  ensure(($w|strip_offer)==$n and ($t|strip_offer)==$n;"control trace changed") |
  ensure(all([$n,$s,$w,$t][];all(.baseline.passes[];has("job_evidence")|not));"job evidence enabled") |
  if $e==null then ensure(all([$s,$w,$t][];.==$n);"untouched row")
  else
    $e.index as $k | $sp.steps[$k] as $step |
    ensure($e.status=="latched" and $e.released and $e.span_verified and
      $sp.assistant_successor==$np.assistant_successor and $sp.assistant_successor.status=="latched" and
      $e.live_index==$sp.assistant_successor.index and $e.index==$e.live_index+1 and
      $e.turn_start==$r.assistant_you_at and ($e.turn_end+1)==$r.assistant_bounds[1] and
      $e.live_source==$r.assistant_live_at and $e.endpoint_source==$r.assistant_in_at and
      $n.prompt[$e.turn_start:($e.endpoint_source+1)]==[617,2097,315] and
      $e.incoming_cursor==$e.live_source and $e.lookup_cursor==$e.live_source and
      $e.offered_source==$e.endpoint_source and $e.offered_token==315 and $e.expected_token==315;"span authority") |
    ensure($sp.steps[:$k]==$np.steps[:$k] and $step.action=="assistant_span_endpoint" and
      $step.kind==4 and $step.entry==[3,0,0,0,0] and $step.emitted==315 and $step.source==$e.endpoint_source and
      $step.proposal_raw==$np.steps[$k].proposal_raw and $step.stock_token==$e.native_token and
      $step.stock_source==$e.native_source and $sp.home_gate.opener_matched==3 and
      $sp.steps[$k+1].incoming_cursor==$e.endpoint_source and
      ([$sp.steps[]|select(.action=="assistant_span_endpoint")]|length)==1;"realized endpoint or downstream gate") |
    ensure($wrong.status=="wrong_address" and $wrong.span_verified and ($wrong.released|not) and
      $wrong.offered_source==$r.user_in_at and $wrong.offered_token==315 and $wrong.endpoint_source==$e.endpoint_source and
      $stale.status=="stale" and ($stale.released|not) and $stale.offered_index==$e.live_index;"rival or stale") |
    ensure(($sp.empty_read|not) and $sp.job_open==$np.job_open;"first-pass opening")
  end |
  {id:$id,reached:($e!=null),endpoint:$e.endpoint_source,native:exact($n;$g),span:exact($s;$g)}
] | ensure(([.[]|select(.reached)]|length)==4 and ([.[]|select(.reached)|.endpoint]|unique|length)>1;"finite strata and shifted addresses")
