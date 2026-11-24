def ensure($test;$message): if $test then . else error($message) end;
def no_offer: del(.baseline.passes[].assistant_successor,.baseline.passes[].job_evidence);
def decision_fields_removed:
  del(.job_evidence,.discarded,.unresolved_missed,.direct_retry_evidence.retry_event_ordinals,
      .miss_events[].resolution);
def paired($base;$treat):
  $base.baseline.passes[0] as $n | $treat.baseline.passes[0] as $t |
  $t.job_evidence as $e |
  ($n|decision_fields_removed)==($t|decision_fields_removed) and
  $e.copy_verified and $e.status=="accepted" and
  $e.index==2 and $e.expected_source==$n.job_open.expected_source and $e.offered_source==$e.expected_source and
  $e.expected_token==$n.job_open.offered_token and $e.offered_token==$e.expected_token and
  $e.job_entry_start==$e.expected_source+1 and $t.steps[3].source==$e.job_entry_start and
  ([$e.events[]|select(.outcome=="accepted")|.form]|sort)==[9,33,1223];
def events_ok($base;$treat):
  $base.baseline.passes[0] as $n | $treat.baseline.passes[0] as $t |
  $t.job_evidence as $e |
  all(range(0; $n.miss_events|length); . as $k |
    $n.miss_events[$k] as $old | $t.miss_events[$k] as $new |
    if $e.resolved_ordinals|index($k) then
      $old.index==2 and $old.resolution=="unresolved" and $new.resolution=="job_opener_alternative"
    else $old==$new end) and
  [$t.miss_events | to_entries[]|select(.value.resolution=="unresolved")|.key]==$e.outstanding_ordinals and
  $e.outstanding_ordinals==$t.direct_retry_evidence.retry_event_ordinals;
def meta($row;$r):
  $row.baseline as $b | {first_exact:($b.passes[0].reply==$r.gold),final_exact:($b.passes[-1].reply==$r.gold),
  retry:$b.empty_read_retry,outstanding:$b.passes[0].direct_retry_evidence.retry_event_ordinals};
($refs[0]|INDEX(.id)) as $ref | . as $all |
ensure(all(.[];length==8);"finite size") |
[range(0;8) as $i | [$all[] | .[$i]] as [$n,$a,$b,$ab,$aw,$bw,$st] |
  $n.id as $id | $ref[$id] as $r | $n.baseline.passes[0] as $np |
  ensure(all([$a,$b,$ab,$aw,$bw,$st][];.id==$id);"id") |
  ensure(all([$aw,$bw,$st][];no_offer==$n);"wrong source or stale changed behavior") |
  ensure(all([$n,$a,$b,$ab,$aw,$bw,$st][];.baseline.passes[1:]==[] or .baseline.passes[1:]==$n.baseline.passes[1:]);"retry changed") |
  if $np.job_open==null then
    ensure(all([$a,$b,$ab,$aw,$bw,$st][];.==$n);"unreached changed")
  else
    $a.baseline.passes[0] as $ap | $ap.assistant_successor as $s | $s.index as $k |
    $aw.baseline.passes[0].assistant_successor as $f | $bw.baseline.passes[0].job_evidence as $w |
    $st.baseline.passes[0].job_evidence as $stale |
    ensure($s.status=="latched" and $s.turn_start==($r.first_prompt|length) and
      $s.expected_source==$s.turn_start+1 and $s.offered_source==$s.expected_source and
      $s.expected_source<$s.turn_end and $s.native_source==$s.turn_start and $s.native_token==617 and
      $np.steps[$k].source==$s.turn_start and $np.steps[$k].emitted==617 and $ap.steps[:$k]==$np.steps[:$k] and
      $ap.steps[$k].action=="assistant_next" and $ap.steps[$k].source==$s.expected_source and
      $ap.steps[$k].entry==[3,0,0,0,0] and $ap.steps[$k].emitted==$n.prompt[$s.expected_source] and
      $ap.steps[$k+1].incoming_cursor==$s.expected_source;"A physical successor") |
    ensure($f.status=="wrong_address" and $f.offered_source!=$s.expected_source and $f.offered_token==$s.expected_token and
      $f.offered_source>=$aw.home_locator.current_user[0] and $f.offered_source<$aw.home_locator.current_user[1];"A wrong") |
    ensure($w.status=="wrong_address" and $w.offered_token==$w.expected_token and $w.offered_source!=$w.expected_source and
      $w.offered_source>=$bw.home_locator.current_user[0] and $w.offered_source<$bw.home_locator.current_user[1] and
      $w.resolved_ordinals==[] and $stale.status=="stale" and $stale.offered_index!=$stale.index and
      $stale.offered_source==$stale.expected_source and $stale.resolved_ordinals==[];"B wrong or stale") |
    ensure(paired($n;$b) and paired($a;$ab) and events_ok($n;$b) and events_ok($a;$ab);"B evidence or factorial isolation")
  end |
  {id:$id,stop:$r.terminal_action,reached:($np.job_open!=null),native:meta($n;$r),a:meta($a;$r),b:meta($b;$r),ab:meta($ab;$r)}
] | ensure(([.[]|select(.reached)]|length)==4 and ([.[]|select(.reached|not)]|length)==4;"finite strata")
