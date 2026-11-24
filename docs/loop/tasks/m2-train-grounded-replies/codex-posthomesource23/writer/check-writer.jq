def ensure($x;$why): if $x then . else error($why) end;
def attempt: .baseline.passes[0];
def meta($gold): {first:(attempt.reply==$gold),returned:(.baseline.reply==$gold),retry:.baseline.empty_read_retry,
    steps:(attempt.steps|length),remaining:attempt.direct_retry_evidence.retry_event_ordinals};
def generated($base;$changed;$ref):
  ($base|attempt) as $b | ($changed|attempt) as $p | $p.suffix_read as $s | $s.index as $k |
  $b.steps[$k] as $old | $p.steps[$k] as $new |
  $s.status=="applied" and $s.home_source==$ref.home.value_start and $s.period_source==$ref.home.period_at and
  $s.period_index==$p.home_span.period_index and $k==$s.period_index+1 and
  $p.steps[:$k]==$b.steps[:$k] and $b.reply[:$k]==$p.reply[:$k] and
  $s.incoming_cursor==$s.period_source and $s.lookup_cursor==$s.period_source and
  $s.native_token==$old.stock_token and $s.native_source==$old.stock_source and
  $s.selected_token==$old.emitted and $s.selected_source==$old.source and
  $s.offered_token==$ref.job.ids[0] and $s.offered_token!=$s.selected_token and
  $s.offered_source==$ref.job.value_start and $s.offered_source!=$s.selected_source and
  $new.action=="post_home_wrong_source" and $new.kind==4 and $new.entry==[3,0,0,0,0] and
  $new.source==$s.offered_source and $new.attempt_source==$s.offered_source and $new.emitted==$s.offered_token and
  $new.proposal_raw==$old.proposal_raw and $new.stock_token==$old.stock_token and
  $new.stock_source==$old.stock_source and $p.reply[$k]==$new.emitted and
  ($p.steps[$k+1]// $p.exhaustion).incoming_cursor==$s.offered_source and
  ([$p.steps[]|select(.action=="post_home_wrong_source")]|length)==1 and
  $p.home_span==$b.home_span and $p.assistant_span==$b.assistant_span and
  ([$p.miss_events[]|select(.index<=$k)|del(.resolution,.decision)]==
   [$b.miss_events[]|select(.index<=$k)|del(.resolution,.decision)]);
($refs[0]|INDEX(.id)) as $ref | ($gold[0]|INDEX(.id)) as $gs | . as $all |
ensure(all(.[];length==10);"size") |
[range(0;10) as $i | [$all[]|.[$i]] as [$n,$g,$wn,$wg,$neg] |
  $n.id as $id | $gs[$id].gold as $gold | $ref[$id] as $r | ($g|attempt.period_evidence) as $e |
  ensure(all($all[];.[$i].id==$id and all(.[$i].baseline.passes[1:][];has("suffix_read")|not));"id or retry scope") |
  ensure(($neg|attempt|has("suffix_read")|not);"unverified opener") |
  if $e==null then ensure($wn==$n and $wg==$g;"unreached")
  else
    ensure(generated($n;$wn;$r) and generated($g;$wg;$r);"physical perturbation, native prefix and next lookup") |
    ensure(($wn|attempt.steps)==($wg|attempt.steps) and ($wn|attempt.suffix_read)==($wg|attempt.suffix_read) and
      ($wg|attempt.period_evidence.status)=="accepted" and
      ($wg|attempt.period_evidence.resolved_ordinals)==$e.resolved_ordinals and
      ($wn|meta($gold).first|not) and ($wg|meta($gold).first|not);"cross-policy generation and evidence") |
    ensure(all([$wn,$wg][]; (.baseline.passes[0].direct_retry_evidence.retry_event_ordinals|length>0)==.baseline.empty_read_retry) and
      $wn.baseline.passes[1:]==$n.baseline.passes[1:] and
      ($wg.baseline.passes[1:]==[] or $wg.baseline.passes[1:]==$n.baseline.passes[1:]);"unmodified fallback")
  end |
  {id:$id,reached:($e!=null),clean_boundary:($wn|attempt.suffix_read.selected_token),native:($n|meta($gold)),gated:($g|meta($gold)),
     wrong_native:($wn|meta($gold)),wrong_gated:($wg|meta($gold))}
] | ensure(([.[]|select(.reached)|.clean_boundary]|sort)==[1,1,617,617,2997,2997];"EOS and continuation coverage")
