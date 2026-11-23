def hist:group_by(.)|map({value:.[0],n:length});
def slim:if .==null then null else {source,token,entry} end;
($spans[0]|INDEX(.id)) as $s|($relation[0].rows|INDEX(.id)) as $rel|
[.[] as $r|$r.baseline.passes|to_entries[]|.key as $attempt|.value as $p|
 $p.role_handoff as $h|$h.relation.event as $v|select($v!=null)|
 ($h.release.index+1) as $i|($s[$r.id].job_entry_start-2) as $job|($s[$r.id].job_value_end) as $period|
 $p.steps[$i] as $actual|
 {id:$r.id,attempt:$attempt,discarded:$p.discarded,mode:$h.relation.mode,
  status:$v.status,index:$v.index,expected:$job,source_period:$period,observed:$actual.source,emitted:$actual.emitted,form:$actual.form,
  actual_entry:$actual.entry,proposal:($v.proposal|slim),selected:($v.selected|slim),rejected:($v.rejected|slim),
  returned:($v.emitted|slim),candidate:($v.candidate|slim),
  at_key_successor:($v.index==$i and $h.key_recovery.consumed_token!=null),
  native_question:($v.proposal.source!=null and $v.proposal.source==$v.question_tail_address
      and $r.prompt[$v.question_tail_address]==$v.question_tail_token and $v.proposal.token==$v.question_tail_token),
  native_rejected:($v.proposal!=null and $v.rejected!=null and $v.rejected.source==$v.proposal.source and $v.rejected.token==$v.proposal.token),
  bound_emission:($v.emitted.source==$actual.source and $v.emitted.token==$actual.emitted),
  changed_address:($v.emitted.source!=$v.proposal.source),real_same_token_rival:(
    $v.candidate.source!=null and $v.candidate.source!=$job and $r.prompt[$v.candidate.source]==$r.prompt[$job] and $v.candidate.token==$r.prompt[$job]),
  rival_followed_by_is:(if $v.candidate.source==null then false else $r.prompt[$v.candidate.source+1]==$r.prompt[$job+1] end),
  annotated_relation:($rel[$r.id].relation.token_range[0]==$job),
  annotated_question:($v.question_tail_address==$rel[$r.id].question_word.token_range[0]),
  annotated_rival:($v.candidate.source!=null and $v.candidate.source==$rel[$r.id].decoy.token_range[0]),
  source_target:($v.candidate.source==$job and $v.expected_source==$job),
  actual_decl_through_period:([$p.steps[$i:$i+($period-$job+1)][]|.source]==[range($job;$period+1)]),
  incumbent_reads:[$h.job_reads[]?|[.index,.source,.token]],period_read:$h.job_period}]|
{phases:[group_by(.attempt)[]|{attempt:first.attempt,n:length,at_key_successor:map(.at_key_successor)|hist,states:map(.status)|hist,
 native_question:map(.native_question)|hist,native_rejected:map(.native_rejected)|hist,
 bound_emission:map(.bound_emission)|hist,changed_address:map(.changed_address)|hist,
 real_same_token_rival:map(.real_same_token_rival)|hist,rival_followed_by_is:map(.rival_followed_by_is)|hist,
 candidate_decl:map(.source_target)|hist,annotated_relation:map(.annotated_relation)|hist,annotated_question:map(.annotated_question)|hist,annotated_rival:map(.annotated_rival)|hist,actual_decl_through_period:map(.actual_decl_through_period)|hist,
 selection:map([.proposal.entry,.selected.entry,.actual_entry,.form,.emitted])|hist}],
 examples:[group_by([.attempt,.status,.emitted])[]|.[0]]}
