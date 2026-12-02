include "common";

INDEX($dispatch[0].rows[];.id) as $by_prompt |
INDEX($records[]|.transcript|=fromjson;.id) as $by_capture |
INDEX($grades[0].rows[];.id) as $by_grade |
[$causal[0].rows[] as $r |
  $by_prompt[$r.id] as $prompt | $by_grade[$r.id] as $grade |
  $by_capture[$r.id].transcript.turns[0] as $lead |
  ($lead.prompt_ids|length) as $assistant_start |
  ($assistant_start+($lead.reply_ids|length)-1) as $assistant_end |
  $r.arms.history.passes[0] as $h | $r.arms.both.passes[0] as $b |
  select($b.job_carry!=null) |
  ($b.job_carry.anchor_index) as $anchor |
  first_difference($h.reply;$b.reply) as $divergence |
  $h.steps[$divergence] as $d |
  {id:$r.id,intent:$grade.intent,wording:$grade.wording,anchor:$anchor,
   first_history_both_token_divergence:($divergence-$anchor),
   history_divergence:{form:$d.form,token:$d.emitted,source:$d.source,
      earlier_assistant:($d.source!=null and $d.source>=$assistant_start and $d.source<$assistant_end)},
   both_divergence:($b.steps[$divergence]|{form,token:.emitted,source}),
   arms:(reduce ("history","both") as $p ({};
      $r.arms[$p].passes[0] as $pass |
      ([$pass.miss_events[]|select(.resolution=="unresolved")][0]) as $miss |
      $miss.decision.witness as $w |
      $pass.job_carry.restore_lookup as $restore |
      $pass.steps[$restore.index] as $after |
      .[$p]={
        first_unresolved_offset:($miss.index-$anchor),miss_form:$miss.form,miss_entry:$miss.entry,
        failed_binding:$miss.dependency.failure,
        actual_source:$pass.steps[$miss.index].source,
        original_job_address:$prompt.job_entry_start,
        witness_entry:$w.entry,witness_form:$w.form,witness_right:$w.right,
        witness_source:$w.source,known_source_before_current_turn:($w.source<$miss.decision.current_turn_floor),
        expected_combined_copy_address:$miss.decision.expected_copy,
        action:$miss.decision.action,
        first_decision:($pass.job_carry.decisions[0]|{form:.lookup.winner.form,token:.emitted_token,source:.emitted_source}),
        first_after_restore:{kind:$after.kind,form:$after.form,source:$after.source,emitted:$after.emitted,
           outcome:$restore.outcome},
        discarded:$pass.discarded,retained_anchor:$r.arms[$p].passes[-1].job_carry.anchor_index,
        exact_first_pass:$grade.arms[$p].pass_scores[0].exact,
        full_original_source:$grade.arms[$p].pass_scores[0].full_third_addressed}))
   }] |
if length==96 then . else error("anchored cause cohort dimensions differ") end
