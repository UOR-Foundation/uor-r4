def ensure($x;$why): if $x then . else error($why) end;
def without_period: del(.baseline.passes[].period_evidence);
def before: .baseline.passes[0];
def meta($gold): {first:(before.reply==$gold),returned:(.baseline.reply==$gold),retry:.baseline.empty_read_retry};
def unaffected($n;$t):
  ($n|before) as $a | ($t|before) as $b |
  $a.steps==$b.steps and $a.reply==$b.reply and $a.terminal==$b.terminal and $a.home_span==$b.home_span;
def resolved($t):
  ($t|before) as $p | $p.job_evidence as $j |
  $j.status=="accepted" and $j.copy_verified and
  [$j.events[]|.form]==[1223,33,9] and ($j.resolved_ordinals|length)==3 and
  all($j.resolved_ordinals[]; . as $k | $p.miss_events[$k].index==2 and
     $p.miss_events[$k].resolution=="job_opener_alternative");
($refs[0]|INDEX(.id)) as $ref | ($gold[0]|INDEX(.id)) as $gs | . as $all |
ensure(all(.[];length==8);"size") |
[range(0;8) as $i | [$all[]|.[$i]] as [$n,$w,$j,$jw,$g,$gw,$h,$v,$ic,$st,$u] |
  $n.id as $id | $gs[$id].gold as $gold | $ref[$id] as $r |
  ($g|before.period_evidence) as $e | ($g|before.assistant_span) as $op |
  ensure(all($all[];.[$i].id==$id);"id") |
  if ($n|before.job_open)==null then
    ensure(all($all[];.[$i]==$n);"untouched")
  else
    ensure($e.status=="accepted" and $e.evaluation_phase=="before_retry" and
      $e.endpoint_source==$op.endpoint_source and $e.opener_index==$op.index-2 and
      $e.home_source==$r.home.value_start and $e.period_source==$r.home.period_at and
      $e.offered_source==$e.period_source and $e.offered_token==16 and $e.expected_token==16 and
      $e.verified_through_index==$e.period_index and $e.period_index==($g|before.home_span.period_index) and
      $e.verified_steps==$r.home.period_at+1-$r.home.value_start;"accepted period and physical prefix") |
    ensure(resolved($g) and resolved($j) and resolved($jw) and resolved($u) and ($g|without_period)==$j and
      $e.outstanding_ordinals==[] and $e.resolved_ordinals==($g|before.job_evidence.resolved_ordinals) and
      unaffected($n;$g) and unaffected($w;$jw) and ($gw|without_period)==$w and
      ($gw|before.period_evidence.status)=="opener_unverified";"crossed policies") |
    ensure(all([$h,$v,$ic,$st][];without_period==$n and (before|has("job_evidence")|not) and before.period_evidence.resolved_ordinals==[]);
      "failed home controls changed native output") |
    ($h|before.period_evidence) as $hr | ($v|before.period_evidence) as $vr |
    ($ic|before.period_evidence) as $ir | ($st|before.period_evidence) as $sr |
    ensure($hr.status=="wrong_period_address" and $hr.offered_source==$r.job.period_at and $hr.offered_source!=$hr.period_source and
      $hr.offered_home_source==$hr.home_source and $hr.offered_token==$hr.expected_token and
      $vr.status=="wrong_value_address" and $vr.offered_home_source==$r.job.value_start and $vr.offered_home_source!=$vr.home_source and
      $vr.offered_home_token==$vr.expected_home_token and $vr.offered_source==$vr.period_source;"independent same-token addresses") |
    ensure($ir.status=="incomplete_copy" and $ir.verified_through_index==$e.period_index-1 and $ir.verified_steps==$e.verified_steps-1 and
      $sr.status=="cursor_mismatch" and $sr.offered_period_cursor==$sr.period_incoming_cursor-1 and
      $sr.verified_through_index==$ir.verified_through_index;"incomplete or stale guard") |
    ($u|before.period_evidence) as $extra | $extra.outstanding_ordinals as $left |
    ensure(($u|before.miss_events[$left[0]]) as $m | $extra.status=="accepted" and $extra.resolved_ordinals==$e.resolved_ordinals and ($left|length)==1 and
      ($m.index==1 and $m.resolution=="unresolved" and
      $u.baseline.empty_read_retry and $u.baseline.passes[1:]==$n.baseline.passes[1:] );"unrelated ordinal") |
    ensure($n.baseline.empty_read_retry and $w.baseline.empty_read_retry and ($g.baseline.empty_read_retry|not) and
      ($jw.baseline.empty_read_retry|not) and ($g|meta($gold).first) and ($jw|meta($gold).returned|not);"finite behavior")
  end |
  {id:$id,reached:($e!=null),native:($n|meta($gold)),wrong:($w|meta($gold)),job:($j|meta($gold)),job_wrong:($jw|meta($gold)),
   gated:($g|meta($gold)),gated_wrong:($gw|meta($gold)),gated_home_rival:($h|meta($gold))}
] | ensure(([.[]|select(.reached)]|length)==4;"coverage")
